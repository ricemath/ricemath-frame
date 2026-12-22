"""Build independent C/Java call pairs from the local header for binding checks."""
from pathlib import Path
from generate import ROOT, metadata, camel, cls
DEST = ROOT / 'java/src/test'
(DEST/'c').mkdir(exist_ok=True)
c=['#include "ricemath_frame.h"', '#include <stdio.h>', '#include <stdlib.h>', 'int main(void) {', 'rm_frame_error_detail detail;']
j=['package com.ricemath.frame;', 'import java.nio.file.Files;', 'import java.nio.file.Path;', 'import java.util.List;', '/** Compares Java calls with independently invoked C results. */', 'public final class ReferenceTest {', 'private ReferenceTest() { }', 'private static int row;', 'private static List<String> rows;', 'private static void compare(String name, Object... arrays) {', 'String[] fields = rows.get(row++).split("\\t");', 'if (!fields[0].equals(name)) throw new AssertionError(name);', 'int k = 1;', 'for (Object array : arrays) {', 'int n = java.lang.reflect.Array.getLength(array);', 'for (int i = 0; i < n; i++) {', 'double got = ((Number)java.lang.reflect.Array.get(array, i)).doubleValue();', 'double want = Double.parseDouble(fields[k++]);', 'if (Double.doubleToLongBits(got) != Double.doubleToLongBits(want)) throw new AssertionError(name + " got " + got + " expected " + want);', '}}', 'if (k != fields.length) throw new AssertionError("output count " + name);', '}', '/** Run comparisons.\n * @param args C result path\n * @throws Exception if a comparison fails\n */', 'public static void main(String[] args) throws Exception {', 'rows = Files.readAllLines(Path.of(args[0]));']
def literal(value, single, java=False):
    if isinstance(value,int): value=float(value)
    return str(value)+('f' if single else '')
def values_for(name, typ, n):
    scalar={'e':200.,'g':80.,'a':1.,'area':2.,'i':3.,'iy':3.,'iz':4.,'j':1.,'l':4.,'b':3.,'x':2.,'p':1.,'w':-2.,'w1':-2.,'w2':-3.,'n':2.,'release':2,'alpha':0.001,'dt':3.,'dt_grad':2.,'depth':2.,'cos':0.6,'sin':0.8,'p_cr':10.,'first_order':2.,'k1':2.,'k2':3.}
    if n == 0: return scalar.get(name,1.)
    if name=='start': return [0.]*n
    if name=='end': return [4.]+[0.]*(n-1)
    if name=='up': return [0.,0.,1.]
    if name=='load': return [-1.,-2.,1.,3.]
    if name=='d': return [0.,0.,0.,0.1,0.2,0.3]
    return [float(i+1) for i in range(n)]
for name,parsed,ret in metadata:
    single=name.endswith('_f32'); base=name.removesuffix('_f32'); t='float' if single else 'double'; jt=t
    model=any(typ.startswith('rm_frame_') for typ,_,_,_,_ in parsed)
    c.append('{');j.append('{')
    outs=[];ca=[];ja=[]
    if model:
        truss=base.startswith(('truss','bar_')); n=4 if truss else 6
        suffix='_f32' if single else ''
        c += [f'const {t} nodes[2][2] = {{{{0,0}},{{4,0}}}};',f'rm_frame_support{suffix} support = {{0, {{1,1,{0 if truss else 1}}}, {{0,0,0}}}};',f'rm_frame_nodal_load{suffix} load = {{1, {{-1,-2,0}}}};']
        if truss:
            # Fix both transverse degrees so the one-bar model is stable.
            c += [f'rm_frame_support{suffix} supports[2] = {{support, {{1, {{0,1,0}}, {{0,0,0}}}}}};',f'rm_frame_bar{suffix} bar = {{0,1,200,2}};',f'rm_frame_truss{suffix} model = {{nodes,2,&bar,1,supports,2,&load,1}};']
            cn='TrussF32' if single else 'Truss'; bar='BarF32' if single else 'Bar'
            st='SupportF32' if single else 'Support';ld='NodalLoadF32' if single else 'NodalLoad'
            j += [f'Frame.{cn} model = new Frame.{cn}(new {t}[] {{0,0,4,0}}, new Frame.{bar}[] {{new Frame.{bar}(0,1,200,2)}}, new Frame.{st}[] {{new Frame.{st}(0,new int[] {{1,1,0}},new {t}[3]),new Frame.{st}(1,new int[] {{0,1,0}},new {t}[3])}},new Frame.{ld}[] {{new Frame.{ld}(1,new {t}[] {{-1,-2,0}})}});']
        else:
            c += [f'rm_frame_member{suffix} member = {{0,1,200,2,3,0}};', f'rm_frame_member_load{suffix} ml = {{0, {{0,1,0,0,1,0}}}};',f'rm_frame_frame{suffix} model = {{nodes,2,&member,1,&support,1,&load,1,&ml,1}};']
            cn='FrameF32' if single else 'FrameModel';m='MemberF32' if single else 'Member';st='SupportF32' if single else 'Support';ld='NodalLoadF32' if single else 'NodalLoad';ml='MemberLoadF32' if single else 'MemberLoad'
            j += [f'Frame.{cn} model = new Frame.{cn}(new {t}[] {{0,0,4,0}},new Frame.{m}[] {{new Frame.{m}(0,1,200,2,3,0)}},new Frame.{st}[] {{new Frame.{st}(0,new int[] {{1,1,1}},new {t}[3])}},new Frame.{ld}[] {{new Frame.{ld}(1,new {t}[] {{-1,-2,0}})}},new Frame.{ml}[] {{new Frame.{ml}(0,new {t}[] {{0,1,0,0,1,0}})}});']
    for typ,arg,ptr,width,const in parsed:
        if typ.startswith('rm_frame_'):
            ca+=['&model'];ja+=['model'];continue
        ct=typ;jtype={'size_t':'long','int32_t':'int'}.get(typ,typ)
        if ptr:
            size=width
            vals=None
            if model:
                size={'axial':1,'strain':1,'prescribed':n,'work':n*(n+1),'disp':n,'react':n,'out':1 if truss else 6,'iterations':1}.get(arg,size)
                vals=[0.]*size
                if arg=='strain': vals=[0.01]
            elif width: vals=values_for(arg,typ,width)
            elif arg in {'a','band'}: vals=[4.,1.,1.,3.] if arg=='a' else [4.,0.,3.,1.];size=4
            elif arg=='b': vals=[1.,2.];size=2
            elif arg=='k': vals=[float(i%7==0) for i in range(36)];size=36
            elif arg in {'f','v'}: vals=[1.,2.,3.,4.,5.,6.];size=6
            elif arg=='cases': vals=[1.,2.,3.,4.];size=4
            elif arg=='factors': vals=[2.,3.];size=2
            elif arg=='out': size=1 if ret not in {'void','float[]','double[]'} else 2; vals=[0.]*size
            else: raise ValueError((name,arg))
            if vals is None: vals=[0.]*size
            cv=', '.join(str(v) for v in vals)
            if typ=='size_t': cv=', '.join(str(int(v)) for v in vals)
            c += [f'{ct} {arg}[{size}] = {{{cv}}};']
            jv=', '.join(str(int(v)) if typ=='size_t' else literal(v,single) for v in vals)
            # Returned arrays are allocated by the binding.
            if not (arg=='out' and ret!='void'):
                j += [f'{jtype}[] {camel(arg)} = new {jtype}[] {{{jv}}};']
                ja += [camel(arg)]
            ca += [f'({t} (*)[6]){arg}' if arg == 'out' and base == 'member_end_forces' else arg]
            if not const and arg not in {'work','a','k','f','v','band','b'} or (not const and not model): outs += [(arg,size)]
        else:
            if model:
                val={'max_iter':20,'tol':0.001,'axial_len':1,'strain_len':1,'prescribed_len':n,'work_len':n*(n+1),'disp_len':n,'react_len':n,'out_len':1}.get(arg,1)
            else:
                val={'a_len':4,'k_len':36,'band_len':4,'count':2,'len':2,'n':6 if base.startswith('inclined') else 2,'node':1,'bw':1}.get(arg,values_for(arg,typ,0))
            if base == 'check_slices': val={'n':3,'work':12,'disp':3,'react':3}[arg]
            if typ in {'int32_t','size_t'}: cv=str(int(val));jv=cv+('L' if typ=='size_t' else '')
            else: cv=str(float(val));jv=literal(float(val),single)
            ca+=[cv];ja+=[jv]
    method=camel(name if name=='check_slices_f32' else base)
    c+=['int status = rm_frame_'+name+'('+', '.join(ca+['&detail'])+');',f'if (status != 0) {{ fprintf(stderr, "{name}: %d %s\\n", status, detail.reason); return 1; }}', f'printf("{name}");']
    invocation='Frame.'+method+'('+', '.join(ja)+')'
    if ret!='void':
        j += [ret+' result = '+invocation+';']
        output='result' if ret.endswith('[]') else 'new '+ret+'[] {result}'
    else:
        j += [invocation+';']
        output=', '.join(camel(arg) for arg,_ in outs)
    for arg,size in outs:
        c += [f'for (size_t i = 0; i < {size}; i++) printf("\\t%.17g", (double){arg}[i]);']
    c+=['printf("\\n");','}']
    j += ['compare("'+name+'"'+(', '+output if output else '')+');','}']
c+=['return 0;','}'];j+=['if (row != rows.size()) throw new AssertionError("reference row count");','System.out.println("C reference: " + row + " functions passed");','}','}']
(DEST/'c/reference.c').write_text('\n'.join(c)+'\n')
(DEST/'java/com/ricemath/frame/ReferenceTest.java').write_text('\n'.join(j)+'\n')
