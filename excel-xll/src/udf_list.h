UDF(frame_local_stiffness, FRAME_LOCAL_STIFFNESS, LOCAL, "The local stiffness of a plane frame element. E kN/m^2, A m^2, I m^4, L m; entries kN/m, kN, kN m; consistent units.")
UDF(frame_global_stiffness, FRAME_GLOBAL_STIFFNESS, FRAME, "The global stiffness of a plane frame element. E kN/m^2, A m^2, I m^4, start/end [x,y] m; entries kN/m, kN, kN m; consistent units.")
UDF(truss_global_stiffness, TRUSS_GLOBAL_STIFFNESS, TRUSS, "The global stiffness of a pinned truss bar. E kN/m^2, A m^2, start/end [x,y] m; entries kN/m; consistent units.")
UDF(frame_local_geometric_stiffness, FRAME_LOCAL_GEOMETRIC_STIFFNESS, GEOMETRIC, "The consistent local geometric stiffness of a frame element. N force (positive in tension), L length; entries force/length, force, force times length.")
