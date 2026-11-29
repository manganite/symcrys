# Security policy

The crate `symcrys` computes crystallographic symmetry. It has no required runtime dependencies
(`serde` is optional), does no I/O (no network, no file system) and contains no `unsafe` code. Input
that makes it panic, loop without end or allocate without bound is a bug worth reporting. Only the
latest released version receives fixes. A vulnerability that affects an application built on the
crate can also be reported in that application's repository.

## Reporting a vulnerability

Please do **not** open an issue. While the repository is private, report it to the owner of the
repository directly; once it is public, report it privately under
**Security → Report a vulnerability**
([how to report privately](https://docs.github.com/en/code-security/how-tos/report-and-fix-vulnerabilities/report-privately)).
Helpful details are the affected version and file, and the input that shows the problem.
