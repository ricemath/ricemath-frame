!> Coverage: each function of the C header with an uncertainty form (name_u) is in the Fortran
!> module, with a generic interface rm_frame_<name>. A missing function fails the test and is named.
program test_coverage
  implicit none
  character(len=*), parameter :: header = "../capi/include/ricemath_frame_uncertain.h"
  character(len=*), parameter :: module_file = "src/ricemath_frame_uncertain.f90"
  character(len=:), allocatable :: module_text
  character(len=2000) :: line
  integer :: unit, ios, p, q, found, missing
  call read_all(module_file, module_text)
  open (newunit=unit, file=header, status="old", action="read", iostat=ios)
  if (ios /= 0) then
    print "(a)", "coverage: header not present, skipped"
    stop
  end if
  found = 0
  missing = 0
  do
    read (unit, "(a)", iostat=ios) line
    if (ios /= 0) exit
    p = index(line, "int32_t rm_frame_")
    if (p == 0) cycle
    p = p + len("int32_t rm_frame_")
    q = index(line(p:), "_u(")
    if (q == 0) cycle
    if (index(line(p:p + q - 1), "_f32") > 0) cycle
    found = found + 1
    if (index(module_text, "interface rm_frame_" // line(p:p + q - 2) // new_line("a")) == 0) then
      print "(2a)", "coverage: missing in fortran/: ", line(p:p + q - 2)
      missing = missing + 1
    end if
  end do
  close (unit)
  if (found < 30) error stop "coverage: the header lists too few functions"
  if (missing > 0) error stop "coverage: functions are missing"
  print "(a,i0,a)", "coverage: ", found, " uncertainty functions are in fortran/"

contains

  subroutine read_all(path, text)
    character(len=*), intent(in) :: path
    character(len=:), allocatable, intent(out) :: text
    character(len=2000) :: row
    integer :: u, st
    text = ""
    open (newunit=u, file=path, status="old", action="read")
    do
      read (u, "(a)", iostat=st) row
      if (st /= 0) exit
      text = text // trim(row) // new_line("a")
    end do
    close (u)
  end subroutine read_all
end program test_coverage
