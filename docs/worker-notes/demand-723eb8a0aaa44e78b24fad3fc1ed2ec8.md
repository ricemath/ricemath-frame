I will group frame3d global stiffness section values in a documented public struct.
I will preserve arithmetic order, update callers and API documentation, and remove the lint exception.
I will prove the change with Rust tests, lint checks, and the configured project gate.
The new Rust test failed on the old API as expected; Section3 and all identified callers are now updated without changing arithmetic.
