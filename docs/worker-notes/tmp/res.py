import re,sys
C="[COBOL](https://github.com/ricemath/ricemath-frame/blob/main/cobol/README.md) | "
for f in sys.argv[1:]:
    s=open(f).read()
    def r(m):
        theirs=m.group(2)
        if "COBOL" not in theirs:
            theirs=theirs.replace("| [R](","| "+C+"[R](",1)
        return theirs
    s=re.sub(r"<<<<<<< HEAD\n(.*?)=======\n(.*?)>>>>>>> [0-9a-f]+\n",r,s,flags=re.S)
    open(f,"w").write(s)
f="tools/check_pages.py"
s=open(f).read()
s=s.replace('''<<<<<<< HEAD
    "JavaScript and TypeScript|wasm/js/README.md,C|docs/c-api.md,COBOL|cobol/README.md,"
    "R|r/README.md,Perl|docs/perl.md,"
    "Java|#java,Ada|docs/ada.md,Kotlin|#kotlin,Fortran|#fortran,MATLAB and Octave|docs/matlab.md,"
=======
    "JavaScript and TypeScript|wasm/js/README.md,C|docs/c-api.md,R|r/README.md,Perl|docs/perl.md,"
''','''    "JavaScript and TypeScript|wasm/js/README.md,C|docs/c-api.md,COBOL|cobol/README.md,"
    "R|r/README.md,Perl|docs/perl.md,"
''')
s=re.sub(r">>>>>>> [0-9a-f]+\n","",s,count=1)
s=re.sub(r'<<<<<<< HEAD\n    pages = \[.*?\n=======\n(.*?)>>>>>>> [0-9a-f]+\n',lambda m:'    pages = ["README.md", "python/README.md", "wasm/js/README.md", "go/README.md", "r/README.md", "cobol/README.md"]\n    pages += ["fortran/README.md"]\n',s,flags=re.S)
open(f,"w").write(s)
