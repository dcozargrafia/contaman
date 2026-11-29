# Security policy

contaman is a local desktop app: it has no server and no login, and its data stays in a SQLite file on your machine. It does read the internet for automatic updates (see [README](README.md#updates)).

## Supported versions

Only the latest release is supported. If a vulnerability is fixed, the fix ships in a new release; older versions are not patched. The version is in `package.json` and shown in the sidebar foot ("contaman 1.3.0").

## Report a vulnerability privately

Do **not** open a public issue, a pull request or a discussion for a security problem: a public report tells everyone how to exploit it before there is a fix.

Use GitHub private vulnerability reporting: open the **Security** tab of this repository and click **Report a vulnerability** ([direct link](https://github.com/dcozargrafia/contaman/security/advisories/new)). The report stays private between you and the maintainer until an advisory is published.

Please include:

- What the problem is and why it matters (for example: reading the database file, tampering with an update, writing outside the backup folder).
- The contaman version (sidebar foot) and the macOS version.
- The steps to reproduce it, as short and concrete as you can, with made-up data instead of your real accounts and amounts.
- Any proof of concept, log or file that helps. Do not attach your real `contaman.db`.

## What to expect

This is a personal project, so responses are best effort and there is no bounty: expect an acknowledgement when the maintainer can, and a fix in the next release if the report is confirmed. If the report is valid, the maintainer publishes a GitHub security advisory and credits you unless you ask otherwise. If it is not a security problem, you will be asked to open a normal issue (see [CONTRIBUTING.md](CONTRIBUTING.md)).
