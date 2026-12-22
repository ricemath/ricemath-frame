"""Generate Java signatures and model records from the repository C header."""
import re
from pathlib import Path
ROOT = Path(__file__).resolve().parent.parent
OUT = ROOT / 'java/src/main/java/com/ricemath/frame'
header = (ROOT / 'capi/include/ricemath_frame.h').read_text()
def camel(s):
    a = s.split('_')
    return a[0] + ''.join(x.title() for x in a[1:])
def cls(s):
    return ''.join(x.title() for x in s.removeprefix('rm_frame_').split('_')) + ('Model' if s == 'rm_frame_frame' else '')
structs = {}
for body, name in re.findall(r'typedef struct \{([^}]+)\}\s*(rm_frame_\w+);', header):
    if name == 'rm_frame_error_detail':
        continue
    fields = []
    for raw in body.split(';'):
        raw = raw.strip()
        if not raw:
            continue
        m = re.match(r'const (double|float) \(\*(\w+)\)\[2\]', raw)
        if m:
            typ, field = m.groups(); jt = typ + '[]'; code = 'P'; count = 2
        else:
            m = re.fullmatch(r'(?:const )?(\w+)\s*(\*\s*)?(\w+)(?:\[(\d+)\])?', raw)
            if not m:
                raise ValueError(raw)
            typ, ptr, field, count = m.groups()
            if typ == 'size_t' and field.startswith('n_'):
                continue
            jt = {'size_t':'long', 'int32_t':'int'}.get(typ, cls(typ) if typ.startswith('rm_frame_') else typ)
            if ptr or count:
                jt += '[]'
            code = 'P' if ptr else {'size_t':'z','int32_t':'i','double':'d','float':'f'}[typ]
            count = int(count or 1)
        fields.append((field, jt, code, count))
    structs[name] = fields
lines = ['package com.ricemath.frame;', '', '/** Linear elastic mechanics over the C library. Use consistent units. */', 'public final class Frame {', '    private Frame() { }']
for name, fields in structs.items():
    params = ', '.join(jt + ' ' + camel(n) for n,jt,_,_ in fields)
    doc = '\n'.join('     * @param ' + camel(n) + ' ' + ('flat x,y coordinates' if n == 'nodes' else n.replace('_',' ') + ' in consistent caller units') for n,_,_,_ in fields)
    lines += ['    /** C model value.\n' + doc + '\n     */', '    public record ' + cls(name) + '(' + params + ') { }']
lines += ['    /** Error category decoded from a C error code.\n     * @param code encoded C error\n     * @return category */', '    public static FrameException.Kind errorKind(int code) { return FrameException.Kind.from(Native.fixedInt("error_kind", code)); }', '    /** Error category name.\n     * @param code encoded C error\n     * @return name */', '    public static String errorKindName(int code) { return Native.fixedString("error_kind_name", code); }', '    /** Library version.\n     * @return version */', '    public static String version() { return Native.fixedString("version"); }']
protos = re.findall(r'int32_t rm_frame_(\w+)\(([^;]+)\);',header)
metadata = []
for name, sig in protos:
    if name == 'error_kind': continue
    params=[]; args=[]; codes=[]; checks=[]; ret='void'; outvar=None; fixed=None
    parsed=[]
    for part in sig.split(','):
        part=part.strip()
        if part == 'rm_frame_error_detail *detail': continue
        m=re.fullmatch(r'(const )?(\w+)\s*(\*\s*)?(\w+)(?:\[(\d+)\])?',part)
        matrix=re.fullmatch(r'(const )?(double|float) \(\*(\w+)\)\[(\d+)\]',part)
        if matrix:
            const,typ,n,count=matrix.groups(); ptr='*'; count=int(count)
        elif m:
            const,typ,ptr,n,count=m.groups(); count=int(count or 0)
        else: raise ValueError(part)
        if n == 'out' and name.startswith('member_end_forces'):
            count = 0
        parsed.append((typ,n,bool(ptr or count),count,const))
    for typ,n,ptr,count,const in parsed:
        jn=camel(n)
        jt={'size_t':'long','int32_t':'int'}.get(typ,cls(typ) if typ in structs else typ)
        code='P' if ptr else {'size_t':'z','int32_t':'i','double':'d','float':'f'}[typ]
        if ptr and typ not in structs: jt+='[]'
        if n=='out' and (count or typ=='size_t' or name.startswith('frame3d_amplify')):
            fixed=count or 1; outvar=jn; ret=jt if count else jt.removesuffix('[]')
        else:
            params.append(jt+' '+jn)
        args.append(jn); codes.append(code)
        if ptr and typ not in structs:
            need=str(count) if count else None
            lens=dict((pn, pn) for _,pn,_,_,_ in parsed)
            if n+'_len' in lens: need=camel(n+'_len')
            if n == 'out' and name.startswith('member_end_forces'): need='Math.multiplyExact(outLen, 6L)'
            if n=='b': need='n'
            if n=='f': need='n'
            if n=='v': need='n'
            if n=='iterations': need='1'
            if n=='cases': need='Math.multiplyExact(count, len)'
            if n=='factors': need='count'
            if n=='out' and name.startswith('frame3d_combine'): need='len'
            if need: checks.append('Native.requireLength('+jn+', '+need+', "'+n+'");')
        elif not ptr and typ=='size_t':
            checks.append('Native.requireCount('+jn+', "'+n+'");')
    # Dense safety beyond declared slice lengths: C validates these, no raw dereference before checking.
    if outvar:
        lines += []
    docs=['    /** '+name.replace('_',' ') + ' in consistent caller units.']
    docs += ['     * @param '+p.split()[-1]+' '+p.split()[-1]+' (arrays use C row-major order; lengths are counts)' for p in params]
    if ret!='void': docs+=['     * @return '+('output values' if ret.endswith('[]') else 'output value')]
    docs += ['     * @throws FrameException if the C library rejects the input','     */']
    lines += docs + ['    public static '+ret+' '+camel(name if name == 'check_slices_f32' else name.removesuffix('_f32'))+'('+', '.join(params)+') {']
    if outvar: lines+=['        '+({'double':'double','float':'float','size_t':'long'}[next(t for t,n,_,_,_ in parsed if n=='out')])+'[] out = new '+({'double':'double','float':'float','size_t':'long'}[next(t for t,n,_,_,_ in parsed if n=='out')])+'['+str(fixed)+'];']
    lines += ['        '+c for c in checks]
    lines += ['        Native.call("'+name+'", "'+''.join(codes)+'", '+', '.join(args)+');']
    if ret!='void': lines+=['        return out'+('' if ret.endswith('[]') else '[0]')+';']
    lines += ['    }']
    metadata.append((name,parsed,ret))
lines+=['}']
(OUT/'Frame.java').write_text('\n'.join(lines)+'\n')
# Model encoding uses explicit header field layouts, with platform C padding in Native.layout.
model=['package com.ricemath.frame;', '', 'final class Models {', '    private Models() { }', '    static Native.Struct encode(Object value) {']
for name,fields in structs.items():
    cn=cls(name);model+=['        if (value instanceof Frame.'+cn+' v) {']
    codes=''; values=[]
    for n,jt,code,count in fields:
        jn=camel(n)
        if code=='P':
            codes+='Pz';values+=['v.'+jn+'()', 'Long.valueOf(v.'+jn+'().length'+(' / 2' if n=='nodes' else '')+')']
            if n=='nodes': model+=['            if (v.nodes().length % 2 != 0) throw new IllegalArgumentException("nodes must contain x,y pairs");']
        else:
            codes+=code*count
            if count>1:
                model+=['            Native.requireLength(v.'+jn+'(), '+str(count)+', "'+n+'");']
                values+=['v.'+jn+'()['+str(i)+']' for i in range(count)]
            else: values+=['v.'+jn+'()']
    model+=['            return new Native.Struct("'+codes+'", new Object[] {'+', '.join(values)+'});','        }']
model+=['        throw new IllegalArgumentException("unknown model record: " + value.getClass());','    }','}']
(OUT/'Models.java').write_text('\n'.join(model)+'\n')
# The Java page keeps the shared plain words and adds exact Java signatures.
shared = (ROOT / 'docs/pages/functions.md').read_text()
sections = {}
for match in re.finditer(r'^### (\w+)[^\n]*\n(.*?)(?=^##|\Z)', shared, re.M | re.S):
    sections[match.group(1)] = match.group(2).strip()
reference = (ROOT / 'python/README.md').read_text()
languages = next(line for line in reference.splitlines() if line.startswith('**Languages:**'))
languages = languages.replace('[Java (under construction)](https://github.com/ricemath/ricemath-frame/blob/main/docs/pages/under-construction.md#java)', '[Java](https://github.com/ricemath/ricemath-frame/blob/main/java/README.md)')
footer = reference[reference.rfind('\n---\n'):]
page = '''# ricemath-frame for Java

''' + languages + '''

This library tells you how beams and bars move and what forces they carry.
It returns displacements, support reactions and member forces.
It calculates mechanics. A qualified person must check each structural use.
It does not decide whether a design is safe.

Use Java 22 or later. The package has no third-party dependency.

## Install

Download the [Java sources](https://github.com/ricemath/ricemath-frame/tree/main/java)
and a matching C shared library, or build the C library with Cargo:

```sh
cargo build --offline --locked -j 2 --release -p ricemath-frame-capi
mkdir -p target/java
javac --release 22 -Xlint:all -Werror -d target/java java/src/main/java/com/ricemath/frame/*.java
jar --create --file target/ricemath-frame.jar -C target/java com/ricemath/frame
```

Add the jar to your class path. The native file is `libricemath_frame_capi.so` on Linux,
`libricemath_frame_capi.dylib` on macOS, or `ricemath_frame_capi.dll` on Windows.
Its platform and architecture must match your JVM.
The loader tries `-Dricemath.frame.lib=/absolute/path/to/the/file`, then
`RICEMATH_FRAME_LIB`, then a jar resource, then the system library path.
Jar resources may be at the jar root or at
`com/ricemath/frame/native/<platform>-<architecture>/<filename>`.
The platform is the lowercase `os.name` with non-alphanumeric characters removed;
the architecture is `os.arch` (for example `linux-amd64`).
The loader extracts a resource to a temporary file and removes it when the JVM exits.
If all attempts fail, the error names the property and expected file.
Always run Java with `--enable-native-access=ALL-UNNAMED`.

## Example

Save this complete program as `Example.java`:

```java
import com.ricemath.frame.Frame;
import com.ricemath.frame.FrameException;
import java.util.Arrays;

public class Example {
    public static void main(String[] args) {
        System.out.println(Arrays.toString(Frame.fefUniform(-2.0, 3.0)));
        try {
            Frame.fefUniform(1.0, -1.0);
        } catch (FrameException error) {
            System.out.println(error.kind + ": " + error.field);
        }
    }
}
```

```sh
javac --release 22 -cp target/ricemath-frame.jar Example.java
java --enable-native-access=ALL-UNNAMED -cp target/ricemath-frame.jar:. -Dricemath.frame.lib="$PWD/target/release/libricemath_frame_capi.so" Example
```

Output:

```text
[0.0, 3.0, 1.5, 0.0, 3.0, -1.5]
INVALID_INPUT: l
```

## Errors

`FrameException` is unchecked. Its `kind` is an enum: `INVALID_INPUT`, `UNSTABLE`,
`NO_VALUE`, `NULL_POINTER`, `PANIC`, or `UNKNOWN_ERROR`.
Its message includes the kind, field and reason. Its public fields copy the C detail:
`code`, `set`, `expected`, `found`, `index`, `expectedValue`, `foundValue`, `field`, `reason`.
`set` uses bits 1, 2, 4, 8 and 16 for the five optional numeric fields in that order.
Unsigned integer fields keep the C bits; use `Long.toUnsignedString` to display them.
A bad Java array length fails with `IllegalArgumentException` before a C call.
Null Java objects fail with `NullPointerException` before a C call.
A missing library raises `UnsatisfiedLinkError` (possibly wrapped by class initialization).
No status number is returned by a fallible method.

## Inputs and results

All methods are static on `Frame`. Use one consistent set of length and force units.
Use radians for rotations, force per area for elastic moduli, area for cross sections,
length to the fourth power for second moments, and force per length for distributed loads.
Use the same temperature unit for thermal coefficients and temperature changes.
Matrices are flat arrays in row-major order. Nodes are flat `[x, y, x, y, ...]` arrays.
The local x axis runs from start to end; local y is turned by +90 degrees.
Global x points right, y points up. Positive moments turn counterclockwise.
End forces are `[N1, V1, M1, N2, V2, M2]`, acting on the member.

Each C model struct is an immutable Java record on `Frame`: `Bar`, `Member`, `Support`,
`NodalLoad`, `MemberLoad`, `Truss`, `FrameModel`, and matching records ending in `F32`.
The single-precision frame model is `FrameF32`.
Record array components remain caller-owned. Supports use three integer fix flags and
three spring stiffnesses. Nodal loads use three force components; the third is a moment.
Trusses ignore the rotation component. Release codes are 0 neither, 1 start, 2 end, 3 both.
Model array counts come from array lengths. Node indices start at zero.

Fixed-size C outputs are returned as Java arrays. A scalar C output is returned as a scalar.
For a solve, supply work, displacement and reaction arrays and their lengths.
Use `workLen(n)` for work space, where `n` is the total degree count.
Trusses have two degrees per node; frames have three.
Other slice methods keep the C argument order and explicit lengths in counts of values.
`memberEndForces` has `outLen` member rows and needs `6 * outLen` values.
Mutable slice methods return `void` and write Java arrays on success only.
Input and output arrays are copied through a confined arena for each call.
No native model or array memory survives a call. A call does not retain a Java array.
Independent calls may run from multiple threads. Do not change the same array during a call.

The header has no callback parameter, so no callback interface is required.
Every header function is available. The two `check_slices` entries take only counts,
so their Java names are `checkSlices` and `checkSlicesF32` rather than an overload.
Methods with float inputs select the `_f32` C entry; other numeric inputs select f64.

## Functions

'''
for fixed_name, signature, text in [
 ('errorKind','FrameException.Kind errorKind(int code)','Decode a C error code to an error enum. The input is an encoded C error; this is a diagnostic utility, not a fallible operation.'),
 ('errorKindName','String errorKindName(int code)','Return the static C name for an encoded C error.'),
 ('version','String version()','Return the C library version as text.')]:
    page += '### '+fixed_name+'\n\n`'+signature+'`\n\n'+text+'\n\n'
for name,parsed,ret in metadata:
    method = camel(name if name == 'check_slices_f32' else name.removesuffix('_f32'))
    base = name.removesuffix('_f32')
    if name.endswith('_f32') and name != 'check_slices_f32':
        continue
    sigs=[]
    for other,ps,r in metadata:
        if other.removesuffix('_f32') != base: continue
        if base == 'check_slices' and other != name: continue
        types=[]
        for t,n,ptr,width,_ in ps:
            if n=='out' and r!='void': continue
            jt={'size_t':'long','int32_t':'int'}.get(t, cls(t) if t in structs else t)
            if ptr and t not in structs: jt+='[]'
            types.append(jt+' '+camel(n))
        sigs.append('`'+method+'('+', '.join(types)+')` → `'+r+'`')
    page+='### '+method+'\n\n'+'\n\n'.join(sigs)+'\n\n'
    if base in sections: page+=sections[base]+'\n\n'
    elif base in {'truss_check','frame_check'}: page+='Check the model records and indices. The method returns normally for valid input and throws `FrameException` on an error. Counts and indices have no units.\n\n'
    elif base == 'check_slices': page+='Check work, displacement and reaction slice lengths for `n` degrees of freedom. Return the required degree count. All inputs and the result are counts.\n\n'
    else:
        extra = {
            'ldlt_solve': 'Solve the symmetric positive definite system A x = b. Supply a flat n by n matrix in a (aLen entries) and n right-hand-side entries in b. Only the lower triangle is read. The method factors a in place and replaces b with x. The units of x are those of b divided by those of a.',
            'frame3d_rotation': 'Give three length-three vectors: start and end positions in length units, and an up direction. Up must not be parallel to the member. Return a flat 3 by 3 rotation matrix with the local axes as rows. Rotation entries are dimensionless.',
            'frame3d_local_stiffness': 'Give elastic moduli e and g (force per area), area (length squared), iy, iz and torsion constant j (length to the fourth power), and length l. Return the flat 12 by 12 local stiffness matrix. Each node has x, y, z translations followed by x, y, z rotations.',
            'frame3d_global_stiffness': 'Give e, g, area, iy, iz and j as for frame3dLocalStiffness, plus start, end and up vectors as for frame3dRotation. Return the flat 12 by 12 stiffness matrix in global axes.',
            'frame3d_amplify_p_delta_af': 'Give a first-order result, compressive force p and critical force pCr in the same force units. Return firstOrder divided by (1 - p/pCr), in the units of firstOrder. The force p must be below pCr.',
            'frame3d_combine': 'Give count load cases, each with len values, flattened in cases, and count dimensionless factors. Write len values to out: the sum of each case times its factor. Each output keeps the units of its case values.',
            'inclined_rotation': 'Give dimensionless direction cosine cos and sine sin. Return a flat 3 by 3 node rotation matrix, acting on x, y and rotation. The direction must have unit length.',
            'inclined_restrain': 'Give the flat dense stiffness matrix k (kLen entries), n load entries f, zero-based node, and direction cosine and sine. Rotate that node into the inclined axes and restrain local y. Update k and f in place. Matrix and load units are unchanged.',
            'inclined_restore': 'Give n displacement values v in inclined axes, the zero-based node, and direction cosine and sine. Rotate the node values back to global axes in place. Translations keep length units and rotation keeps radians.',
            'half_bandwidth': 'Give a flat n by n dense matrix a, with aLen entries. Return the greatest distance from the diagonal of a nonzero lower-triangle entry. The result is a count.',
            'band_from_dense': 'Give a flat n by n dense matrix a (aLen entries) and half-bandwidth bw. Write its lower band to band, whose bandLen must be at least n times (bw + 1). In each row the diagonal comes first, then the entries moving left. Values keep the units of a.',
            'band_ldlt_solve': 'Give lower-band storage band (bandLen entries), half-bandwidth bw, and n right-hand-side entries b. Factor band and replace b with the solution. Storage has n rows of bw + 1 entries, with the diagonal first. Solution units are those of b divided by those of the stiffness.',
        }
        page += extra.get(base, 'Use the typed inputs shown in the signature, in the consistent units described above. Array outputs follow the C row-major order.') + '\n\n'

# Public Rust helpers that have no C entry are not part of the Java API.
exports=[]
for body in re.findall(r'^pub use [\w:]+::\{?([^;]*?)\}?;', (ROOT/'src/lib.rs').read_text(), re.M):
    exports += [n.strip() for n in body.split(',') if re.fullmatch(r'[a-z][a-z0-9_]*',n.strip())]
available={n.removesuffix('_f32') for n,_,_ in metadata}
missing=[n for n in exports if n not in available]
if missing:
    page+='Not in this language: '+', '.join(missing)+'\n\nThese Rust helpers have no C entry in this library.\n\n'
page+='## Release notes\n\n### 0.2.0\n\nJava 22 bindings for all C functions, both precisions, model records, and detailed errors.\n'+footer
(ROOT/'java/README.md').write_text(page)
