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
            if n+'_len' in lens: need=camel(n+'_len') + (' * 6L' if matrix and n=='out' else '')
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
