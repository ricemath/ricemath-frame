# Language coverage

Each language folder should offer the same functions as the C header. A function that a language
does not have yet is listed in `tools/language_gaps.txt`. A function that a language cannot have, or
that has another name there, gets a row in the table below with the reason. The check
`tools/check_language_functions.py` compares the header, the languages and this table.

| language | function | reason |
| --- | --- | --- |
