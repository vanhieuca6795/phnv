# Security policy

## Supported versions

Only the latest published release on the default branch receives security
fixes. Older releases are not maintained.

## Reporting a vulnerability

Please do not open a public issue for a security problem.

Report it privately through GitHub's private vulnerability reporting:

1. Open the repository's **Security** tab.
2. Choose **Report a vulnerability**.
3. Include the affected version, operating system, the source or file format
   involved, and the smallest steps or sample that shows the problem.

If private reporting is not enabled yet, open an issue that asks for a private
channel without technical details or exploit steps.

Useful reports include:

- a crash, hang, out-of-memory condition, or unchecked read triggered by a
  crafted disk image or file candidate;
- a path traversal, symlink, overwrite, or permission problem in recovery
  output;
- a flaw in update signature verification, download handling, or release
  packaging;
- a bypass of the read-only source guarantee or the recovery destination check.

## What to expect

The maintainer will try to acknowledge a report within 7 days, confirm the
scope, and agree on a disclosure date. Please allow time for a fix and a
release before publishing details.

## Out of scope

- Recovered documents, archives, and executables are untrusted data. Reclaim
  identifies candidates; it does not scan them for malware.
- Damage caused by using a failing drive; stop reading it and consult a
  professional recovery service.
- Problems in operating system drivers, firmware, or third-party build tools
  that are not caused by Reclaim's own code.

## Safe testing

Never test against a drive that contains data you need. Use a raw disk image
and save recovered files to a separate drive or temporary folder.
