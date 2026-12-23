# Limits of cloud sessions (claude.ai)

- Claude commits with its own signed identity, not with the address that `AGENTS.md` names for the
  maintainer's computer.
- Tag push and the tag API fail (403).
- GraphQL is blocked, so no `gh pr create` or `gh issue view`. Use REST:
  `gh api repos/manganite/symcrys_rust/pulls -f title=… -f head=<branch> -f base=main -f body=…`;
  merge with `gh api -X PUT repos/manganite/symcrys_rust/pulls/N/merge -f merge_method=merge`.
- A draft pull request cannot be marked ready (GraphQL only): open regular pull requests.
- The session's GitHub access rewrites the "Generated with Claude Code" footer of pull request
  texts; put the session link on its own line above it.
