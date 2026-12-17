program cantilever
  use, intrinsic :: iso_c_binding
  use ricemath_frame
  implicit none
  real(c_double), target :: nodes(2, 2)
  type(rm_frame_member), target :: members(1)
  type(rm_frame_support), target :: supports(1)
  type(rm_frame_nodal_load), target :: loads(1)
  type(rm_frame_frame) :: beam
  type(rm_frame_error_detail) :: detail
  real(c_double) :: work(100), disp(6), react(6), out(6)
  integer(c_int32_t) :: code

  ! A steel beam 2 m long, fixed in a wall, with 10 kN down on its tip (units: kN and m).
  nodes(:, 1) = [0.0d0, 0.0d0]
  nodes(:, 2) = [2.0d0, 0.0d0]
  members(1) = rm_frame_member(start=0, end=1, e=200.0d6, area=0.005d0, inertia=8.0d-5, &
      release=RM_FRAME_RELEASE_NEITHER)
  supports(1)%node = 0
  supports(1)%fix = [1, 1, 1]
  loads(1)%node = 1
  loads(1)%force = [0.0d0, -10.0d0, 0.0d0]

  beam%nodes = c_loc(nodes)
  beam%n_nodes = 2
  beam%members = c_loc(members)
  beam%n_members = 1
  beam%supports = c_loc(supports)
  beam%n_supports = 1
  beam%loads = c_loc(loads)
  beam%n_loads = 1

  code = rm_frame_frame_solve(beam, work, size(work, kind=c_size_t), disp, 6_c_size_t, &
      react, 6_c_size_t, detail)
  if (code /= RM_FRAME_OK) then
    print "(2a)", "error: ", rm_frame_chars(detail%reason)
    error stop
  end if
  print "(a,f9.5,a)", "tip moves    ", disp(5), " m"
  print "(a,f9.3,a)", "wall force   ", react(2), " kN"
  print "(a,f9.3,a)", "wall moment  ", react(3), " kN m"

  ! A call that the library rejects: the length is not more than 0.
  code = rm_frame_fef_uniform(-5.0d0, 0.0d0, out, detail)
  print "(6a)", "rejected: ", rm_frame_string(rm_frame_error_kind_name(code)), ", ", &
      rm_frame_chars(detail%field), ": ", rm_frame_chars(detail%reason)
end program cantilever
