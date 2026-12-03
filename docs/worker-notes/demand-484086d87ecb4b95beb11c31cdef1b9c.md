Plan: 11 of the 21 functions have no C export yet (5 solve/imposed/p_delta, 6 section_*). Add them to capi/src/lib.rs after existing exports, regen header, docs, smoke.c.
Then bind in python/ricemath_frame, add python/tests/test_part2.py, run gate.
