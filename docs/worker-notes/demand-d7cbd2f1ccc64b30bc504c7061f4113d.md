Plan: fix cpan.yml MetaCPAN step quoting (' "v$version").
Add tests/cpan_metacpan_query.rs running step via bash with fake python3 in PATH.
Add one CHANGELOG line under newest section. Run only focused test + clippy/fmt on new file.
fixed clippy findings in tests/cpan_metacpan_query.rs; next: clippy+test
last: test passes, clippy both runs clean, 111 changed lines; committing. ~5 min left.
