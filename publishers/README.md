# Publisher records

Each publisher outside Agent IX has one record here, `<name>.md`. A record is
never deleted, because a name is never given to another publisher. The
[publishing guide](../docs/publishing-modules.md#claim-your-name) explains the
claim.

Copy this template:

```markdown
# acme

| Field | Value |
|---|---|
| GitHub account | acme |
| Account ID | 1234567 |
| Repository | https://github.com/acme/ix-modules |
| Claim | https://github.com/agent-ix/agent-plugins/pull/<number> |
| Proof | https://github.com/acme/ix-modules/blob/<full commit ID>/ix-publisher.txt |
| Accepted | 2027-01-15 by <reviewer> |
| State | active |
```

`State` is `active`, or `left` for a publisher that left or was removed. Only an
Agent IX maintainer changes `State` and `Accepted`.
