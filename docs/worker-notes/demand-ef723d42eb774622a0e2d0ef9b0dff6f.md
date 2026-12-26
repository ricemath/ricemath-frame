# worker notes
- Plan: replace the on: line in .github/workflows/ci.yml with the point 1 text, update any test/script reading the old line, add one CHANGELOG line under Unreleased, run focused checks only.
- Why: the gate runs on every task/ branch push; restricting to shared branches frees the GitHub queue.
- Updated line 530 assertion to new on: text; running node --test on gate-prerequisites.mjs
- Final: node tests 82/82 pass; committing.
