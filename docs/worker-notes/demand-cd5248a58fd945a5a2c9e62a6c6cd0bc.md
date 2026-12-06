I will inspect the retained Go boundary changes and the repository gate requirements.
I will fix the reported gosec findings while preserving the public API and arithmetic order.
I will run focused Go checks and the full project gate, then record the outcome.
The retained helper triggers gosec on unsafe.Pointer conversions; I will replace them with typed scalar pointers and explicit supported array shapes, without suppression.
