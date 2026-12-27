Plan: fix the failed review by making NOTICE match the generator output, adding tools/third_party_notices.py and a gate --check step, copying NOTICE/licences into python/ and checking npm/C copies.
Why: reviews failed on Go TestLicenceFilesEqualRoot (NOTICE differs) and maturin sdist (LICENSE-MIT already added).
- go/NOTICE was stale: copied root NOTICE to go/NOTICE (fixes TestLicenceFilesEqualRoot).
- gate: rm python/ licence copies before maturin sdist (sdist fails with duplicate LICENSE-MIT). Verified sdist builds without them.
- verified: go TestLicence ok, NOTICE --check rc=0, npm/C cp lines present. Next: commit.
