# Worker notes demand-7c3badea70554cf0a2df9f55a7eb3fe4
- Plan: replace bad pypa/gh-action-pypi-publish pin with 7245906f (# v1.14.3) in wheels.yml if present.
- Add tools/check_action_pins.py (--self-test, 644) and call it from tools/gate.sh; check fails on bad pin or non-40-hex sha.
- Fixed gate-prerequisites sandbox: copy tools/check_action_pins.py into sandbox; node tests re-run.
- node gate-prerequisites: 72 pass, 0 fail. Pin check OK. Full gate needs wine/go/maturin not all here; chmod 644 was denied by permissions.
