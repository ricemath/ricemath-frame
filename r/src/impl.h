/* Template: included twice by rmf.c, once for double (SUF empty) and once for float (SUF _f32).
 * Input is one flat vector of doubles in the layout of the fixture records; the output
 * is a new array of doubles. Every function returns the C status code or a negative RMF_ code. */
#define CAT2(a, b) a##b
#define CAT(a, b) CAT2(a, b)
#define F(name) CAT(rm_frame_##name, SUF)
#define TY(name) CAT(name, SUF)

static T *CAT(zeros, SUF)(size_t count) {
  T *p = (T *)R_alloc(count + 1, sizeof(T));
  size_t i;
  for (i = 0; i < count + 1; i++) p[i] = (T)0;
  return p;
}

static int CAT(dec_truss, SUF)(const double *raw, size_t n, TY(rm_frame_truss) * m, size_t *pos, size_t *nn, size_t *ne) {
  size_t c[4], k, j, p = 4, need;
  T(*nodes)[2];
  TY(rm_frame_bar) * bars;
  TY(rm_frame_support) * sup;
  TY(rm_frame_nodal_load) * load;
  if (n < 4) return RMF_BAD_LENGTH;
  for (k = 0; k < 4; k++) {
    if (!rmf_count(raw[k], &c[k])) return RMF_BAD_VALUE;
  }
  need = c[0] * 2 + c[1] * 4 + c[2] * 7 + c[3] * 4;
  if (n - p < need) return RMF_BAD_LENGTH;
  nodes = (T(*)[2])R_alloc(c[0] * 2 + 1, sizeof(T));
  bars = (TY(rm_frame_bar) *)R_alloc(c[1] + 1, sizeof(*bars));
  sup = (TY(rm_frame_support) *)R_alloc(c[2] + 1, sizeof(*sup));
  load = (TY(rm_frame_nodal_load) *)R_alloc(c[3] + 1, sizeof(*load));
  for (k = 0; k < c[0]; k++, p += 2) {
    nodes[k][0] = (T)raw[p];
    nodes[k][1] = (T)raw[p + 1];
  }
  for (k = 0; k < c[1]; k++, p += 4) {
    if (!rmf_count(raw[p], &bars[k].start) || !rmf_count(raw[p + 1], &bars[k].end)) return RMF_BAD_VALUE;
    bars[k].e = (T)raw[p + 2];
    bars[k].area = (T)raw[p + 3];
  }
  for (k = 0; k < c[2]; k++, p += 7) {
    if (!rmf_count(raw[p], &sup[k].node)) return RMF_BAD_VALUE;
    for (j = 0; j < 3; j++) {
      sup[k].fix[j] = (int32_t)raw[p + 1 + j];
      sup[k].spring[j] = (T)raw[p + 4 + j];
    }
  }
  for (k = 0; k < c[3]; k++, p += 4) {
    if (!rmf_count(raw[p], &load[k].node)) return RMF_BAD_VALUE;
    for (j = 0; j < 3; j++) load[k].force[j] = (T)raw[p + 1 + j];
  }
  m->nodes = nodes;
  m->n_nodes = c[0];
  m->bars = bars;
  m->n_bars = c[1];
  m->supports = sup;
  m->n_supports = c[2];
  m->loads = load;
  m->n_loads = c[3];
  *pos = p;
  *nn = c[0];
  *ne = c[1];
  return 0;
}

static int CAT(dec_frame, SUF)(const double *raw, size_t n, TY(rm_frame_frame) * m, size_t *pos, size_t *nn, size_t *ne) {
  size_t c[5], k, j, p = 5, need;
  T(*nodes)[2];
  TY(rm_frame_member) * mem;
  TY(rm_frame_support) * sup;
  TY(rm_frame_nodal_load) * load;
  TY(rm_frame_member_load) * ml;
  if (n < 5) return RMF_BAD_LENGTH;
  for (k = 0; k < 5; k++) {
    if (!rmf_count(raw[k], &c[k])) return RMF_BAD_VALUE;
  }
  need = c[0] * 2 + c[1] * 6 + c[2] * 7 + c[3] * 4 + c[4] * 7;
  if (n - p < need) return RMF_BAD_LENGTH;
  nodes = (T(*)[2])R_alloc(c[0] * 2 + 1, sizeof(T));
  mem = (TY(rm_frame_member) *)R_alloc(c[1] + 1, sizeof(*mem));
  sup = (TY(rm_frame_support) *)R_alloc(c[2] + 1, sizeof(*sup));
  load = (TY(rm_frame_nodal_load) *)R_alloc(c[3] + 1, sizeof(*load));
  ml = (TY(rm_frame_member_load) *)R_alloc(c[4] + 1, sizeof(*ml));
  for (k = 0; k < c[0]; k++, p += 2) {
    nodes[k][0] = (T)raw[p];
    nodes[k][1] = (T)raw[p + 1];
  }
  for (k = 0; k < c[1]; k++, p += 6) {
    if (!rmf_count(raw[p], &mem[k].start) || !rmf_count(raw[p + 1], &mem[k].end)) return RMF_BAD_VALUE;
    mem[k].e = (T)raw[p + 2];
    mem[k].area = (T)raw[p + 3];
    mem[k].inertia = (T)raw[p + 4];
    mem[k].release = (int32_t)raw[p + 5];
  }
  for (k = 0; k < c[2]; k++, p += 7) {
    if (!rmf_count(raw[p], &sup[k].node)) return RMF_BAD_VALUE;
    for (j = 0; j < 3; j++) {
      sup[k].fix[j] = (int32_t)raw[p + 1 + j];
      sup[k].spring[j] = (T)raw[p + 4 + j];
    }
  }
  for (k = 0; k < c[3]; k++, p += 4) {
    if (!rmf_count(raw[p], &load[k].node)) return RMF_BAD_VALUE;
    for (j = 0; j < 3; j++) load[k].force[j] = (T)raw[p + 1 + j];
  }
  for (k = 0; k < c[4]; k++, p += 7) {
    if (!rmf_count(raw[p], &ml[k].member)) return RMF_BAD_VALUE;
    for (j = 0; j < 6; j++) ml[k].fef[j] = (T)raw[p + 1 + j];
  }
  m->nodes = nodes;
  m->n_nodes = c[0];
  m->members = mem;
  m->n_members = c[1];
  m->supports = sup;
  m->n_supports = c[2];
  m->loads = load;
  m->n_loads = c[3];
  m->member_loads = ml;
  m->n_member_loads = c[4];
  *pos = p;
  *nn = c[0];
  *ne = c[1];
  return 0;
}

/* Copy count values of o into a new double array. */
static double *CAT(widen, SUF)(const T *o, size_t count) {
  double *r = (double *)R_alloc(count + 1, sizeof(double));
  size_t i;
  for (i = 0; i < count; i++) r[i] = (double)o[i];
  return r;
}

static int CAT(model_dispatch, SUF)(int fn, const double *raw, size_t n, double **res, size_t *nout, rm_frame_error_detail *d) {
  int truss = fn == 21 || fn == 22 || fn == 41 || fn == 42 || fn == 48;
  int frame = fn == 23 || fn == 24 || fn == 33 || fn == 34 || fn == 35 || fn == 49;
  TY(rm_frame_truss) tm;
  TY(rm_frame_frame) fm;
  size_t p = 0, nn = 0, ne = 0, nd, wl, sc = 0, ex = 0, iters = 0, maxit = 0, i;
  T *strain = NULL, *rest = NULL, *work, *disp, *react, *axial, *out, tol = (T)0;
  T *a;
  int r;
  if (!truss && !frame) return RMF_UNKNOWN;
  r = truss ? CAT(dec_truss, SUF)(raw, n, &tm, &p, &nn, &ne) : CAT(dec_frame, SUF)(raw, n, &fm, &p, &nn, &ne);
  if (r != 0) return r;
  a = CAT(zeros, SUF)(n);
  for (i = 0; i < n; i++) a[i] = (T)raw[i];
  nd = nn * (truss ? 2 : 3);
  wl = nd * (nd + 1);
  if (fn == 41 || fn == 42) {
    if (p >= n || !rmf_count(raw[p], &sc)) return RMF_BAD_LENGTH;
    p++;
    if (n - p < sc) return RMF_BAD_LENGTH;
    strain = a + p;
    p += sc;
  }
  if (fn == 34) {
    if (n - p != 2 || !rmf_count(raw[p], &maxit)) return RMF_BAD_LENGTH;
    tol = a[p + 1];
    p += 2;
  }
  if (fn == 22 || fn == 24 || fn == 33 || fn == 35 || fn == 41 || fn == 42) {
    rest = a + p;
    ex = n - p;
    p = n;
  }
  if (p != n) return RMF_BAD_LENGTH;
  work = CAT(zeros, SUF)(wl);
  disp = CAT(zeros, SUF)(nd);
  react = CAT(zeros, SUF)(nd);
  axial = CAT(zeros, SUF)(ne);
  out = CAT(zeros, SUF)(ne * 6);
  switch (fn) {
    case 48: *nout = 0; return F(truss_check)(&tm, d);
    case 49: *nout = 0; return F(frame_check)(&fm, d);
    case 22: *nout = ne; r = F(bar_forces)(&tm, rest, ex, out, ne, d); break;
    case 42: *nout = ne; r = F(bar_forces_imposed)(&tm, strain, sc, rest, ex, out, ne, d); break;
    case 24: *nout = ne * 6; r = F(member_end_forces)(&fm, rest, ex, (T(*)[6])out, ne, d); break;
    case 21: r = F(truss_solve)(&tm, work, wl, disp, nd, react, nd, d); break;
    case 23: r = F(frame_solve)(&fm, work, wl, disp, nd, react, nd, d); break;
    case 33: r = F(frame_solve_with_axial)(&fm, rest, ex, work, wl, disp, nd, react, nd, d); break;
    case 35: r = F(frame_solve_prescribed)(&fm, rest, ex, work, wl, disp, nd, react, nd, d); break;
    case 41: r = F(truss_solve_imposed)(&tm, strain, sc, rest, ex, work, wl, disp, nd, react, nd, d); break;
    default: r = F(frame_solve_p_delta)(&fm, maxit, tol, axial, ne, work, wl, disp, nd, react, nd, &iters, d); break;
  }
  if (r != 0) return r;
  if (fn == 22 || fn == 42 || fn == 24) {
    *res = CAT(widen, SUF)(out, *nout);
    return 0;
  }
  {
    T *all = CAT(zeros, SUF)(2 * nd + ne + 1);
    for (i = 0; i < nd; i++) {
      all[i] = disp[i];
      all[nd + i] = react[i];
    }
    *nout = 2 * nd;
    if (fn == 34) {
      for (i = 0; i < ne; i++) all[2 * nd + i] = axial[i];
      all[2 * nd + ne] = (T)iters;
      *nout = 2 * nd + ne + 1;
    }
    *res = CAT(widen, SUF)(all, *nout);
  }
  return 0;
}

#define FIX(idx, len, outn, call) \
  case idx: \
    if (n != (len)) return RMF_BAD_LENGTH; \
    *nout = (outn); \
    r = call; \
    break;

static int CAT(dispatch, SUF)(int fn, const double *raw, size_t n, double **res, size_t *nout, rm_frame_error_detail *d) {
  T *a = CAT(zeros, SUF)(n);
  T o[144];
  size_t i, k, m, c, v;
  size_t sz = 0;
  int r = RMF_UNKNOWN;
  for (i = 0; i < n; i++) a[i] = (T)raw[i];
  *nout = 0;
  switch (fn) {
    FIX(0, 4, 36, F(frame_local_stiffness)(a[0], a[1], a[2], a[3], o, d))
    FIX(1, 7, 36, F(frame_global_stiffness)(a[0], a[1], a[2], a + 3, a + 5, o, d))
    FIX(2, 6, 16, F(truss_global_stiffness)(a[0], a[1], a + 2, a + 4, o, d))
    FIX(3, 5, 36, F(released_local_stiffness)(a[0], a[1], a[2], a[3], (int32_t)raw[4], o, d))
    FIX(4, 8, 6, F(released_fixed_end)(a[0], a + 1, (int32_t)raw[7], o, d))
    FIX(5, 6, 2, F(local_load)(a[0], a[1], a + 2, a + 4, o, d))
    FIX(6, 5, 2, F(projected_load)(a[0], a + 1, a + 3, o, d))
    FIX(7, 2, 6, F(fef_uniform)(a[0], a[1], o, d))
    FIX(8, 4, 6, F(fef_partial_uniform)(a[0], a[1], a[2], a[3], o, d))
    FIX(9, 3, 6, F(fef_point)(a[0], a[1], a[2], o, d))
    FIX(10, 3, 6, F(fef_couple)(a[0], a[1], a[2], o, d))
    FIX(11, 5, 6, F(fef_linear)(a[0], a[1], a[2], a[3], a[4], o, d))
    FIX(12, 2, 6, F(fef_axial_uniform)(a[0], a[1], o, d))
    FIX(13, 3, 6, F(fef_axial_point)(a[0], a[1], a[2], o, d))
    FIX(14, 7, 6, F(fef_thermal)(a[0], a[1], a[2], a[3], a[4], a[5], a[6], o, d))
    FIX(15, 10, 3, F(section_forces)(a, a[6], a[7], a[8], a[9], o, d))
    FIX(16, 11, 2, F(section_deflection)(a, a[6], a[7], a[8], a[9], a[10], o, d))
    FIX(25, 10, 3, F(section_forces_point)(a, a[6], a[7], a[8], a[9], o, d))
    FIX(26, 13, 3, F(section_forces_linear)(a, a[6], a[7], a[8], a[9], a[10], a[11], a[12], o, d))
    FIX(27, 10, 3, F(section_forces_couple)(a, a[6], a[7], a[8], a[9], o, d))
    FIX(28, 12, 2, F(section_deflection_point)(a, a[6], a[7], a[8], a[9], a[10], a[11], o, d))
    FIX(29, 12, 2, F(section_deflection_couple)(a, a[6], a[7], a[8], a[9], a[10], a[11], o, d))
    FIX(30, 14, 2, F(section_deflection_linear)(a, a[6], a[7], a + 8, a[12], a[13], o, d))
    FIX(31, 2, 36, F(frame_local_geometric_stiffness)(a[0], a[1], o, d))
    FIX(32, 5, 36, F(frame_global_geometric_stiffness)(a[0], a + 1, a + 3, o, d))
    FIX(37, 6, 36, F(timoshenko_local_stiffness)(a[0], a[1], a[2], a[3], a[4], a[5], o, d))
    FIX(38, 9, 36, F(timoshenko_global_stiffness)(a[0], a[1], a[2], a[3], a[4], a + 5, a + 7, o, d))
    FIX(39, 6, 36, F(spring_local_stiffness)(a[0], a[1], a[2], a[3], a[4], a[5], o, d))
    FIX(40, 11, 6, F(spring_fixed_end)(a[0], a[1], a[2], a[3], a[4], a + 5, o, d))
    FIX(43, 9, 9, F(frame3d_rotation)(a, a + 3, a + 6, o, d))
    FIX(44, 7, 144, F(frame3d_local_stiffness)(a[0], a[1], a[2], a[3], a[4], a[5], a[6], o, d))
    FIX(45, 15, 144, F(frame3d_global_stiffness)(a[0], a[1], a[2], a[3], a[4], a[5], a + 6, a + 9, a + 12, o, d))
    FIX(46, 3, 1, F(frame3d_amplify_p_delta_af)(a[0], a[1], a[2], o, d))
    FIX(47, 2, 9, F(inclined_rotation)(a[0], a[1], o, d))
    case 17: /* ldlt_solve: [a_len, a..., b...] */
      if (n < 1 || !rmf_count(raw[0], &m) || n - 1 < m) return RMF_BAD_LENGTH;
      *nout = n - 1 - m;
      r = F(ldlt_solve)(a + 1, m, a + 1 + m, *nout, d);
      *res = CAT(widen, SUF)(a + 1 + m, *nout);
      return r;
    case 18: { /* work_len: [n] */
      if (n != 1 || !rmf_count(raw[0], &m)) return RMF_BAD_LENGTH;
      r = F(work_len)(m, &sz, d);
      *nout = 1;
      o[0] = (T)sz;
      break;
    }
    case 36: { /* check_slices: [n, work, disp, then react values] */
      size_t w, dd;
      if (n < 3 || !rmf_count(raw[0], &m) || !rmf_count(raw[1], &w) || !rmf_count(raw[2], &dd) || n - 3 < w + dd) return RMF_BAD_LENGTH;
      return F(check_slices)(m, w, dd, n - 3 - w - dd, &sz, d);
    }
    case 50: { /* frame3d_combine: [count, len, factors(count), cases(count*len)] */
      if (n < 2 || !rmf_count(raw[0], &c) || !rmf_count(raw[1], &v) || n - 2 != c + c * v) return RMF_BAD_LENGTH;
      *nout = v;
      {
        T *outv = CAT(zeros, SUF)(v);
        r = F(frame3d_combine)(a + 2 + c, a + 2, c, v, outv, d);
        *res = CAT(widen, SUF)(outv, v);
      }
      return r;
    }
    case 51: { /* inclined_restrain: [n, node, cos, sin, k(n*n), f(n)] */
      if (n < 4 || !rmf_count(raw[0], &m) || !rmf_count(raw[1], &k) || n - 4 != m * m + m) return RMF_BAD_LENGTH;
      r = F(inclined_restrain)(a + 4, m * m, a + 4 + m * m, m, k, a[2], a[3], d);
      *nout = m * m + m;
      *res = CAT(widen, SUF)(a + 4, *nout);
      return r;
    }
    case 52: { /* inclined_restore: [node, cos, sin, v(n)] */
      if (n < 3 || !rmf_count(raw[0], &k)) return RMF_BAD_LENGTH;
      r = F(inclined_restore)(a + 3, n - 3, k, a[1], a[2], d);
      *nout = n - 3;
      *res = CAT(widen, SUF)(a + 3, *nout);
      return r;
    }
    case 53: { /* half_bandwidth: [n, a(n*n)] */
      if (n < 1 || !rmf_count(raw[0], &m) || n - 1 != m * m) return RMF_BAD_LENGTH;
      r = F(half_bandwidth)(a + 1, m * m, m, &sz, d);
      *nout = 1;
      o[0] = (T)sz;
      break;
    }
    case 54: { /* band_from_dense: [n, bw, a(n*n)] */
      T *band;
      if (n < 2 || !rmf_count(raw[0], &m) || !rmf_count(raw[1], &k) || n - 2 != m * m || k > 1000000) return RMF_BAD_LENGTH;
      band = CAT(zeros, SUF)(m * (k + 1));
      r = F(band_from_dense)(a + 2, m * m, m, k, band, m * (k + 1), d);
      *nout = m * (k + 1);
      *res = CAT(widen, SUF)(band, *nout);
      return r;
    }
    case 55: { /* band_ldlt_solve: [n, bw, band(n*(bw+1)), b(n)] */
      if (n < 2 || !rmf_count(raw[0], &m) || !rmf_count(raw[1], &k) || k > 1000000 || n - 2 != m * (k + 1) + m) return RMF_BAD_LENGTH;
      r = F(band_ldlt_solve)(a + 2, m * (k + 1), k, a + 2 + m * (k + 1), m, d);
      *nout = m;
      *res = CAT(widen, SUF)(a + 2 + m * (k + 1), m);
      return r;
    }
    default:
      return CAT(model_dispatch, SUF)(fn, raw, n, res, nout, d);
  }
  if (r == 0) {
    *res = CAT(widen, SUF)(o, *nout);
  }
  return r;
}

#undef FIX
#undef CAT2
#undef CAT
#undef F
#undef TY
