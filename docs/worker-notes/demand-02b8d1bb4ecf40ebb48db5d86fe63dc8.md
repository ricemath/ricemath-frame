Plan: replace every ghcr.io/ricemath/ricemath-gate digest in .github/workflows/ with the fixed sha256; touch nothing else; run node --test on gate-prerequisites.mjs.
Replaced digest in ci.yml and the mjs test constant; running node test next.
Committed; test run green (83/83). Done.
