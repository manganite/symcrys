//! The replay of the ITC baseline pins of symcrys for the point groups and the tensors
//! (`point_groups_itc_baseline.pins.json`, `tensors_itc_baseline.pins.json`) as a regression test
//! of results. Each pin is the result of symcrys for a call that its capture makes in a fixed order
//! and names by an id; the ids are only the address of the pins. The calls are made again here, in
//! the same order and under the same ids, through the compatibility layer (`compat`), and each
//! result is compared with the pinned one by content.
//!
//! A pin of an error is not replayed: errors and input checks are no results (`GUIDE.md` §1). A
//! pin whose input the crate refuses or the layer does not read, and a pin of the reading of input,
//! is not compared, and counted. A
//! result that differs is a failure, unless it is a difference that `tests/pins/DEVIATIONS.md`
//! records and [`super::results`] recognises.

use std::collections::BTreeMap;
use std::fmt::Write;

use serde_json::Value;

use super::compat::{self, Answer};
use super::pins::pin_file;
use super::results::{
    CLASS_KEY, PROPERTY_ORDER, differs_by_class_key, point_positions, reordered, result_part,
};

/// The entry points of symcrys.
pub const CLASSES: &str = "symcrys";
pub const MAGNETIC: &str = "symcrys/magnetic";

/// What the replay gives for one pin: the answer to one call, or the answers to several calls
/// that the pin lists as an array.
#[derive(Debug, Clone)]
enum Replayed {
    One(Answer),
    /// The answers, and whether a part may be `null` for "not found", which then agrees with a
    /// pinned `null`. Elsewhere a pinned `null` agrees with nothing (`compat::same`).
    Parts {
        answers: Vec<Answer>,
        not_found: bool,
    },
}

/// The calls of a capture, in its order: each id with the export it calls and the crate's answer.
#[derive(Default)]
pub struct Replay {
    answers: Vec<(String, Option<String>, Replayed)>,
}

/// The pins of a file, by how their results compare.
#[derive(Debug, Default)]
pub struct Counts {
    /// Pins of an error, not replayed.
    pub error: usize,
    /// Pins of a value whose result agrees.
    pub agree: usize,
    /// Pins of a value whose result differs as an entry of `DEVIATIONS.md` records, by entry.
    pub deviations: BTreeMap<&'static str, usize>,
    /// Pins of a value whose input the crate refuses or the layer does not read, with the reasons.
    pub not_compared: BTreeMap<String, usize>,
}

impl Replay {
    /// Adds the answer to the pin `id`.
    pub fn add(&mut self, id: impl Into<String>, answer: Answer) {
        self.answers.push((id.into(), None, Replayed::One(answer)));
    }

    /// Adds the answer of the export `name` to the pin `id`: the pinned value of a constant is
    /// compared as far as it is a result (`results::result_part`).
    fn add_named(&mut self, id: impl Into<String>, name: &str, answer: Answer) {
        self.answers
            .push((id.into(), Some(name.to_string()), Replayed::One(answer)));
    }

    /// Adds the answers to several calls that the pin `id` lists as an array.
    pub fn add_parts(&mut self, id: impl Into<String>, answers: impl IntoIterator<Item = Answer>) {
        self.push_parts(id, answers, false);
    }

    /// Adds the answers to several calls that the pin `id` lists as an array, each a result or
    /// `null` for "not found".
    pub fn add_parts_or_not_found(
        &mut self,
        id: impl Into<String>,
        answers: impl IntoIterator<Item = Answer>,
    ) {
        self.push_parts(id, answers, true);
    }

    fn push_parts(
        &mut self,
        id: impl Into<String>,
        answers: impl IntoIterator<Item = Answer>,
        not_found: bool,
    ) {
        self.answers.push((
            id.into(),
            None,
            Replayed::Parts {
                answers: answers.into_iter().collect(),
                not_found,
            },
        ));
    }

    /// Adds the crate's answer to a call of symcrys.
    pub fn call(&mut self, id: impl Into<String>, entry: &str, name: &str, args: &[Value]) {
        let answer = call(entry, name, Some(args));
        self.add_named(id, name, answer);
    }

    /// Adds the crate's answer to a constant of symcrys.
    pub fn constant(&mut self, id: impl Into<String>, entry: &str, name: &str) {
        let answer = call(entry, name, None);
        self.add_named(id, name, answer);
    }

    /// Compares the results with the pins of `file`: the replay answers every pin of a value,
    /// in order and under its id, and each result agrees with the pinned one or differs as an entry
    /// of `DEVIATIONS.md` records. Returns the counts.
    pub fn check(self, file: &str) -> Counts {
        let pins = pin_file(file).pins;
        let mut counts = Counts::default();
        let mut values = Vec::new();
        for pin in &pins {
            let id = pin["id"].as_str().expect("an id");
            if pin["value"].get("error").is_some() {
                counts.error += 1;
            } else {
                values.push((id, &pin["value"]));
            }
        }
        let ids: Vec<&str> = values.iter().map(|(id, _)| *id).collect();
        let replayed: Vec<&str> = self.answers.iter().map(|(id, ..)| id.as_str()).collect();
        if let Some(i) = (0..ids.len().max(replayed.len())).find(|&i| ids.get(i) != replayed.get(i))
        {
            panic!(
                "{file}: pin {i} of a value is {:?}, the replay gives {:?} ({} pins of a value, {} \
                 replayed)",
                ids.get(i),
                replayed.get(i),
                ids.len(),
                replayed.len()
            );
        }
        let mut failures = Vec::new();
        for ((id, pinned), (_, name, replayed)) in values.iter().zip(&self.answers) {
            let pinned = result_part(name.as_deref().unwrap_or(""), pinned);
            match verdict(replayed, &pinned) {
                Verdict::Agree => counts.agree += 1,
                Verdict::Deviation(entry) => *counts.deviations.entry(entry).or_default() += 1,
                Verdict::NotCompared(why) => *counts.not_compared.entry(why).or_default() += 1,
                Verdict::Disagree(got) => {
                    failures.push(format!("{id}\n  got:    {got}\n  pinned: {pinned}"));
                }
            }
        }
        assert!(
            failures.is_empty(),
            "{file}: {} of {} pins of a value disagree:\n{}",
            failures.len(),
            values.len(),
            failures.join("\n")
        );
        let recorded = super::read("tests/pins/DEVIATIONS.md");
        for entry in counts.deviations.keys() {
            assert!(
                recorded.contains(entry),
                "DEVIATIONS.md records no {entry:?}"
            );
        }
        let mut summary = String::new();
        writeln!(
            summary,
            "{file}: {} agree, {:?} deviations, {:?} not compared, {} errors",
            counts.agree, counts.deviations, counts.not_compared, counts.error
        )
        .unwrap();
        println!("{summary}");
        counts
    }
}

/// How the result for a pin compares with it.
enum Verdict {
    Agree,
    Deviation(&'static str),
    NotCompared(String),
    Disagree(String),
}

/// The verdict on the replay of a pin of a value.
fn verdict(replayed: &Replayed, pinned: &Value) -> Verdict {
    let got = match replayed {
        Replayed::One(answer) => match answer {
            Answer::Value(v) => v.clone(),
            Answer::NotCompared(why) => return Verdict::NotCompared(why.clone()),
        },
        Replayed::Parts { answers, .. } => {
            let mut values = Vec::new();
            for part in answers {
                match part {
                    Answer::Value(v) => values.push(v.clone()),
                    Answer::NotCompared(why) => return Verdict::NotCompared(why.clone()),
                }
            }
            Value::Array(values)
        }
    };
    let agrees = match (replayed, pinned) {
        // "Not found" is `null` in both.
        (
            Replayed::Parts {
                not_found: true, ..
            },
            Value::Array(p),
        ) => {
            let parts = got.as_array().expect("the parts");
            parts.len() == p.len()
                && parts.iter().zip(p).all(|(g, p)| {
                    if p.is_null() {
                        g.is_null()
                    } else {
                        compat::same(g, p)
                    }
                })
        }
        _ => compat::same(&got, pinned),
    };
    if agrees {
        Verdict::Agree
    } else if differs_by_class_key(&got, pinned, "-62m", "-6m2") {
        Verdict::Deviation(CLASS_KEY)
    } else if reordered(&got, pinned) {
        Verdict::Deviation(PROPERTY_ORDER)
    } else if let Some(entry) = point_positions(&got, pinned) {
        Verdict::Deviation(entry)
    } else {
        Verdict::Disagree(got.to_string())
    }
}

/// The crate's answer to a call of symcrys; a call the layer does not map is a failure of the
/// replay.
pub fn call(entry: &str, name: &str, args: Option<&[Value]>) -> Answer {
    compat::call(entry, name, args).unwrap_or_else(|| panic!("{entry} {name} is not mapped"))
}

/// The value of an answer, for a call whose value the next calls take; the answer itself where
/// it is none, which every pin that depends on it then gives.
pub fn value(answer: Answer) -> Result<Value, Answer> {
    match answer {
        Answer::Value(v) => Ok(v),
        other @ Answer::NotCompared(_) => Err(other),
    }
}

/// A list of numbers as it stands in an id: `1,0.00003,0`, each the shortest decimal that reads
/// back as the number. JavaScript writes the numbers of these ids so, which lie between 10⁻⁶ and
/// 10²¹; outside that range it writes an exponent, and the comparison of the ids fails.
pub fn id_list(v: &[f64]) -> String {
    v.iter().map(f64::to_string).collect::<Vec<_>>().join(",")
}

/// The name of a setting in an id: its full symbol, and for rhombohedral axes that with
/// " (rhombohedral axes)".
pub fn setting_name(setting: &Value) -> String {
    let full = setting["fullSymbol"].as_str().expect("a full symbol");
    if setting["axes"] == "rhombohedral" {
        format!("{full} (rhombohedral axes)")
    } else {
        full.to_string()
    }
}

/// The keys of the magnetic point groups, in the order of the crate, which is the order of the
/// capture (the pin `magnetic.POINT_GROUP_KEYS` compares them).
pub fn magnetic_keys() -> Vec<String> {
    value(call(MAGNETIC, "POINT_GROUP_KEYS", None))
        .expect("the keys of the magnetic point groups")
        .as_array()
        .expect("a list of keys")
        .iter()
        .map(|k| k.as_str().expect("a key").to_string())
        .collect()
}
