!> Numbers with an uncertainty: the gradient agrees with the mpmath reference table, the value has
!> the bits of the plain result, an input near its limit gives a note, a bad std_dev is an error.
program test_uncertain
  use, intrinsic :: iso_c_binding
  use ricemath_frame_uncertain
  implicit none
  character(len=256) :: path
  path = "../tests/data/uncertain_reference.tsv"
  if (command_argument_count() > 0) call get_command_argument(1, path)
  call reference(trim(path), 500)
  call reference("../tests/data/uncertain_reference_scope.tsv", 900)
  call new_forms()
  call plain_bits()
  call near_limit_and_errors()
  call correlation()
  print "(a)", "uncertain: ok"

contains

  subroutine fail(text)
    character(len=*), intent(in) :: text
    print "(2a)", "FAIL: ", text
    error stop 1
  end subroutine fail

  subroutine call_by_name(name, x, out, status)
    character(len=*), intent(in) :: name
    real(c_double), intent(in) :: x(:)
    type(measured_result), intent(out) :: out
    integer(c_int32_t), intent(out) :: status
    type(measured) :: m(15)
    integer :: k
    do k = 1, size(x)
      m(k) = measured(x(k), 0.0d0)
    end do
    select case (name)
    case ("fef_uniform")
      status = rm_frame_fef_uniform(m(1), m(2), out)
    case ("fef_partial_uniform")
      status = rm_frame_fef_partial_uniform(m(1), m(2), m(3), m(4), out)
    case ("fef_point")
      status = rm_frame_fef_point(m(1), m(2), m(3), out)
    case ("fef_couple")
      status = rm_frame_fef_couple(m(1), m(2), m(3), out)
    case ("fef_linear")
      status = rm_frame_fef_linear(m(1), m(2), m(3), m(4), m(5), out)
    case ("fef_axial_uniform")
      status = rm_frame_fef_axial_uniform(m(1), m(2), out)
    case ("fef_axial_point")
      status = rm_frame_fef_axial_point(m(1), m(2), m(3), out)
    case ("frame_local_stiffness")
      status = rm_frame_frame_local_stiffness(m(1), m(2), m(3), m(4), out)
    case ("frame_global_stiffness")
      status = rm_frame_frame_global_stiffness(m(1), m(2), m(3), m(4), m(5), m(6), m(7), out)
    case ("truss_global_stiffness")
      status = rm_frame_truss_global_stiffness(m(1), m(2), m(3), m(4), m(5), m(6), out)
    case ("local_load")
      status = rm_frame_local_load(m(1), m(2), m(3), m(4), m(5), m(6), out)
    case ("projected_load")
      status = rm_frame_projected_load(m(1), m(2), m(3), m(4), m(5), out)
    case ("released_fixed_end")
      status = rm_frame_released_fixed_end(m(1), m(2), m(3), m(4), m(5), m(6), m(7), 1_c_int32_t, out)
    case ("section_forces")
      status = rm_frame_section_forces(m(1), m(2), m(3), m(4), m(5), m(6), m(7), m(8), m(9), m(10), out)
    case ("section_deflection")
      status = rm_frame_section_deflection(m(1), m(2), m(3), m(4), m(5), m(6), m(7), m(8), m(9), m(10), m(11), out)
    case default
      call fail("unknown function " // name)
    end select
  end subroutine call_by_name

  subroutine split(line, fields, n)
    character(len=*), intent(in) :: line
    character(len=64), intent(out) :: fields(5)
    integer, intent(out) :: n
    integer :: start, k
    n = 0
    start = 1
    do k = 1, len_trim(line) + 1
      if (k > len_trim(line)) then
        n = n + 1
        if (n <= 5) fields(n) = line(start:k - 1)
      else if (line(k:k) == char(9)) then
        n = n + 1
        if (n <= 5) fields(n) = line(start:k - 1)
        start = k + 1
      end if
    end do
  end subroutine split

  subroutine reference(path, least)
    character(len=*), intent(in) :: path
    integer, intent(in) :: least
    character(len=2000) :: line
    character(len=64) :: f(5)
    real(c_double) :: x(15), want, got
    type(measured_result) :: out
    integer(c_int32_t) :: status
    integer :: unit, ios, n, o, i, nx, k, rows
    open (newunit=unit, file=path, status="old", action="read")
    rows = 0
    do
      read (unit, "(a)", iostat=ios) line
      if (ios /= 0) exit
      if (line(1:1) == "#") cycle
      call split(line, f, n)
      if (n /= 5) call fail("bad row")
      nx = 1
      do k = 1, len_trim(f(2))
        if (f(2)(k:k) == ",") then
          f(2)(k:k) = " "
          nx = nx + 1
        end if
      end do
      read (f(2), *) x(1:nx)
      read (f(3), *) o
      read (f(4), *) i
      read (f(5), *) want
      call call_by_name(trim(f(1)), x(1:nx), out, status)
      if (status /= 0) call fail("status of " // trim(f(1)))
      got = out%gradient(o + 1, i + 1)
      if (want == 0.0d0) then
        if (abs(got) > 1.0d-12) call fail("zero derivative of " // trim(f(1)))
      else if (abs((got - want) / want) > 1.0d-9) then
        call fail("derivative of " // trim(f(1)))
      end if
      if (out%std_dev(o + 1) /= 0.0d0) call fail("exact inputs give std_dev 0")
      rows = rows + 1
    end do
    close (unit)
    if (rows < least) call fail("too few rows")
  end subroutine reference

  subroutine plain_bits()
    real(c_double) :: plain(6)
    type(measured_result) :: out
    integer(c_int32_t) :: status
    status = rm_frame_fef_uniform(-10.0d0, 4.0d0, plain)
    if (status /= 0) call fail("plain call")
    status = rm_frame_fef_uniform(measured(-10.0d0, 0.5d0), measured(4.0d0, 0.01d0), out)
    if (status /= 0) call fail("uncertain call")
    if (any(transfer(out%value, [0_c_int64_t]) /= transfer(plain, [0_c_int64_t]))) &
        call fail("the value differs from the plain result")
    if (all(out%std_dev == 0.0d0)) call fail("std_dev is not propagated")
  end subroutine plain_bits

  subroutine near_limit_and_errors()
    type(measured_result) :: out
    type(rm_frame_error_detail) :: detail
    integer(c_int32_t) :: status
    ! l = 4 with std_dev 3: l - 2 std_dev is below 0, the result is valid with a note
    status = rm_frame_fef_uniform(measured(-10.0d0, 0.0d0), measured(4.0d0, 3.0d0), out)
    if (status /= 0) call fail("near_limit gives status 0")
    if (all(out%note == 0)) call fail("near_limit gives a note")
    if (note_kind(maxval(out%note)) /= RM_FRAME_NOTE_NEAR_LIMIT) call fail("note kind")
    if (note_input(maxval(out%note)) /= 2) call fail("the note names the input l")
    if (index(note_text(maxval(out%note)), "near_limit") /= 1) call fail("note text")
    ! a negative std_dev is an error
    status = rm_frame_fef_uniform(measured(-10.0d0, -1.0d0), measured(4.0d0, 0.0d0), out, detail)
    if (iand(status, 255) /= RM_FRAME_BAD_STD_DEV) call fail("bad std_dev")
    ! a nominal value outside the range is an error of the plain call
    status = rm_frame_fef_uniform(measured(-10.0d0, 0.0d0), measured(-4.0d0, 0.0d0), out, detail)
    if (status == 0) call fail("l below 0 is an error")
  end subroutine near_limit_and_errors

  subroutine correlation()
    type(measured_result) :: a, b
    real(c_double) :: r(2, 2)
    integer(c_int32_t) :: status
    r = reshape([1.0d0, 0.5d0, 0.5d0, 1.0d0], [2, 2])
    status = rm_frame_fef_uniform(measured(-10.0d0, 0.5d0), measured(4.0d0, 0.1d0), a)
    status = rm_frame_fef_uniform(measured(-10.0d0, 0.5d0), measured(4.0d0, 0.1d0), b, corr=r)
    if (status /= 0) call fail("correlated call")
    if (all(a%std_dev == b%std_dev)) call fail("the correlation changes std_dev")
  end subroutine correlation

  !> The forms of the functions that need a start, an end or a load: the value has the bits of
  !> the plain result and an invalid input is an error.
  subroutine new_forms()
    type(measured_result) :: out
    real(c_double) :: plain(2)
    integer(c_int32_t) :: status
    status = rm_frame_local_load(1.0d0, -2.0d0, [0.0d0, 0.0d0], [3.0d0, 4.0d0], plain)
    status = rm_frame_local_load(measured(1.0d0, 0.1d0), measured(-2.0d0, 0.1d0), measured(0.0d0, 0.0d0), &
        measured(0.0d0, 0.0d0), measured(3.0d0, 0.0d0), measured(4.0d0, 0.0d0), out)
    if (status /= 0) call fail("local_load uncertain call")
    if (any(transfer(out%value, [0_c_int64_t]) /= transfer(plain, [0_c_int64_t]))) &
        call fail("local_load value differs from the plain result")
    status = rm_frame_frame_global_stiffness(measured(-1.0d0, 0.0d0), measured(1.0d0, 0.0d0), measured(1.0d0, 0.0d0), &
        measured(0.0d0, 0.0d0), measured(0.0d0, 0.0d0), measured(3.0d0, 0.0d0), measured(4.0d0, 0.0d0), out)
    if (status == 0) call fail("a negative e is an error")
  end subroutine new_forms
end program test_uncertain
