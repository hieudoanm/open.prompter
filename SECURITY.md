# Security policy

## Supported versions

The `master` branch and the rolling `latest` GitHub Release are supported. Security fixes are applied to the default branch first.

## Reporting a vulnerability

Do not disclose security vulnerabilities in public GitHub issues.

Please report privately through GitHub's private security advisory workflow for
this repository when available, or contact the maintainer through the channels
listed on <https://github.com/hieudoanm>.

Include reproduction steps, affected versions or commits, platform details, and
any relevant logs with secrets and personal data removed.

## Security posture

Open Prompter downloads and installs software artifacts:

- downloads happen over HTTPS and install steps must not execute unexpected
  code paths — no silent execution of downloaded artifacts beyond documented
  platform installer mechanics;
- the catalog is generated data compiled into the binary — entries are
  reviewable in source control;
- no telemetry; user state lives under `~/.open.prompter` only.

## Sensitive areas

Extra review is required for changes involving:

- download verification, archive extraction and install mechanics;
- catalog entries pointing at new download sources;
- filename sanitisation in the download cache;
- device detection and any platform installer invocation.
