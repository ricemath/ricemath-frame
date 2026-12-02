"""Generate independent Timoshenko member stiffness references."""
import argparse
import datetime as dt
import math
import platform
from importlib import import_module
from importlib.metadata import version
from pathlib import Path
import numpy as np
mp = import_module("mpmath")
def oracle(args):
    e, g, a, ash, i, length = map(mp.mpf, args)
    phi = 12*e*i/(g*ash*length**2)
    c = e*i/((1+phi)*length**3)
    b = mp.matrix([[12,6*length,-12,6*length],[6*length,(4+phi)*length**2,-6*length,(2-phi)*length**2],[-12,-6*length,12,-6*length],[6*length,(2-phi)*length**2,-6*length,(4+phi)*length**2]])
    k = mp.matrix(6,6)
    p=e*a/length
    k[0,0]=k[3,3]=p; k[0,3]=k[3,0]=-p
    idx=[1,2,4,5]
    for r in range(4):
        for s in range(4): k[idx[r],idx[s]]=c*b[r,s]
    return k

def generate(date, dtype):
    rows=[]
    for phi_s in ("1e-6","0.01","0.3","1","5"):
      for length_s in ("1","3"):
        args=["200","200", "2", str(12*200*3/(float(phi_s)*200*1.5*float(length_s)**2)),"3",length_s]
        with mp.workdps(60): k=oracle(args)
        arr=np.array([[float(v) for v in row] for row in k],dtype=dtype)
        for r in range(6):
          for s in range(r,6):
            o=k[r,s]; x=float(arr[r,s]); scale=max(abs(o),mp.mpf("1e-300"))
            err=float(abs(mp.mpf(x)-o)/(np.finfo(dtype).eps*scale))
            bound=2**math.ceil(math.log2(max(16,4*err)))
            rows.append(f"timoshenko_local_stiffness\t{r*6+s} {