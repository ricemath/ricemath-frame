package Math::RiceMath::Frame;

use 5.020;
use strict;
use warnings;
our $VERSION = 'v0.1.1';
use Carp           qw(croak);
use Cwd            qw(abs_path);
use File::Basename qw(dirname);
use File::Spec;
use Exporter 'import';
use Math::RiceMath::Frame::FFI;
our @EXPORT_OK;
my $repository_root = dirname( abs_path(__FILE__) );
$repository_root = dirname($repository_root) for 1 .. 4;

# Discovery stays lazy so documentation tools need no native installation.
sub library_names {
    my ($platform) = @_;
    return qw(ricemath_frame_capi.dll libricemath_frame_capi.dll) if $platform eq 'MSWin32';
    return 'libricemath_frame_capi.dylib'                         if $platform eq 'darwin';
    return 'libricemath_frame_capi.so';
}

sub find_library {
    my ( $dirs, $names ) = @_;
    for my $dir ( @{$dirs} ) {
        next if ref $dir || !length $dir;
        for my $name ( @{$names} ) {
            my $path = File::Spec->catfile( $dir, $name );
            return $path if -f $path;
        }
    }
    return;
}

sub optional_library {
    my ($alien) = @_;
    my @paths;
    my $ok;
    if ($alien) {
        $ok = eval { require Alien::RiceMath; @paths = Alien::RiceMath->dynamic_libs; 1; };
    }
    else {
        $ok = eval {
            require FFI::CheckLib;
            @paths = FFI::CheckLib::find_lib( lib => 'ricemath_frame_capi' );
            1;
        };
    }
    return if !$ok;
    for my $path (@paths) {
        return $path if defined $path && -f $path;
    }
    return;
}

sub library_missing {
    my ($names) = @_;
    croak
        bless { message => 'C library missing: RICEMATH_FRAME_LIB='
            . ( $ENV{RICEMATH_FRAME_LIB} // q{} )
            . '; expected '
            . join( q{ or }, @{$names} )
            . '; install https://github.com/ricemath/ricemath-frame/releases' },
        'Math::RiceMath::Frame::Error::LibraryNotFound';
}

sub library_path {
    my @names = library_names($^O);
    if ( defined $ENV{RICEMATH_FRAME_LIB} && length $ENV{RICEMATH_FRAME_LIB} ) {
        return $ENV{RICEMATH_FRAME_LIB} if -f $ENV{RICEMATH_FRAME_LIB};
        library_missing( \@names );
    }
    my $path = optional_library(1);
    return $path if defined $path;
    my @share = map { File::Spec->catdir( $_, qw(auto share dist Math-RiceMath-Frame) ) }
        grep { !ref } @INC;
    $path = find_library( \@share, \@names );
    return $path if defined $path;
    $path = optional_library(0);
    return $path if defined $path;
    my $variable
        = $^O eq 'MSWin32' ? 'PATH'
        : $^O eq 'darwin'  ? 'DYLD_LIBRARY_PATH'
        :                    'LD_LIBRARY_PATH';
    my $separator = $^O eq 'MSWin32' ? qr/;/msx : qr/:/msx;
    my @dirs      = (
        split( $separator, $ENV{$variable} // q{} ),
        qw(/usr/local/lib /usr/lib /opt/homebrew/lib)
    );
    $path = find_library( \@dirs, \@names );
    return $path if defined $path;
    $path
        = find_library( [ File::Spec->catdir( $repository_root, 'target', 'release' ) ], \@names );
    return $path if defined $path;
    library_missing( \@names );
    return;
}

my @functions = (
    [ 'frame_local_stiffness',            'e a i l',                                  36 ],
    [ 'frame_global_stiffness',           'e a i start end',                          36 ],
    [ 'truss_global_stiffness',           'e a start end',                            16 ],
    [ 'frame_local_geometric_stiffness',  'n l',                                      36 ],
    [ 'frame_global_geometric_stiffness', 'n start end',                              36 ],
    [ 'fef_uniform',                      'w l',                                      6 ],
    [ 'fef_partial_uniform',              'w a b l',                                  6 ],
    [ 'fef_point',                        'p a l',                                    6 ],
    [ 'fef_couple',                       'm a l',                                    6 ],
    [ 'ldlt_solve',                       'a b',                                      0 ],
    [ 'work_len',                         'n',                                        1 ],
    [ 'check_slices',                     'n work disp react',                        1 ],
    [ 'local_load',                       'qx qy start end',                          2 ],
    [ 'projected_load',                   'qy start end',                             2 ],
    [ 'released_local_stiffness',         'e a i l release',                          36 ],
    [ 'timoshenko_local_stiffness',       'e g a a_shear i l',                        36 ],
    [ 'timoshenko_global_stiffness',      'e g a a_shear i start end',                36 ],
    [ 'released_fixed_end',               'l fef release',                            6 ],
    [ 'spring_local_stiffness',           'e a i l k1 k2',                            36 ],
    [ 'spring_fixed_end',                 'e i l k1 k2 fef',                          6 ],
    [ 'frame_solve',                      'frame work disp react',                    0 ],
    [ 'member_end_forces',                'frame disp out',                           0 ],
    [ 'frame_solve_with_axial',           'frame axial work disp react',              0 ],
    [ 'frame_solve_p_delta',              'frame max_iter tol axial work disp react', 0 ],
    [ 'frame_solve_prescribed',           'frame prescribed work disp react',         0 ],
    [ 'fef_thermal',                      'e a i alpha dt dt_grad depth',             6 ],
    [ 'truss_solve',                      'truss work disp react',                    0 ],
    [ 'bar_forces',                       'truss disp out',                           0 ],
    [ 'truss_solve_imposed',              'truss strain prescribed work disp react',  0 ],
    [ 'bar_forces_imposed',               'truss strain disp out',                    0 ],
    [ 'fef_linear',                       'w1 w2 a b l',                              6 ],
    [ 'fef_axial_uniform',                'n l',                                      6 ],
    [ 'fef_axial_point',                  'p a l',                                    6 ],
    [ 'section_forces',                   'q w n l x',                                3 ],
    [ 'section_deflection',               'd e i w l x',                              2 ],
    [ 'section_forces_point',             'q p a l x',                                3 ],
    [ 'section_forces_linear',            'q w1 w2 a b l x',                          3 ],
    [ 'section_forces_couple',            'q m a l x',                                3 ],
    [ 'section_deflection_point',         'd e i p a l x',                            2 ],
    [ 'section_deflection_couple',        'd e i m a l x',                            2 ],
    [ 'section_deflection_linear',        'd e i load l x',                           2 ],
);

for my $row (@functions) {
    my ( $base, $args, $length ) = @{$row};
    for my $single ( 0, 1 ) {
        my $name  = $base . ( $single ? '_f32' : q{} );
        my $cname = 'rm_frame_' . ( $base eq 'work_len' ? $base : $name );
        push @EXPORT_OK, $name;
        Math::RiceMath::Frame::FFI::arguments( $name, $args );
        my $call;
        no strict 'refs';    ## no critic (TestingAndDebugging::ProhibitNoStrict) -- Install table entries by public name.
        *{$name} = sub {
            $call //= Math::RiceMath::Frame::FFI::binding( $name, $cname, $args, $length, $single );
            return $call->(@_);
        };
    }
}

1;

__END__

=head1 NAME

Math::RiceMath::Frame - Linear elastic plane frame and truss mechanics

=head1 DESCRIPTION

This distribution binds the RiceMath Frame C library with FFI::Platypus.
Functions are optionally imported by name. Floating arguments default to f64; the _f32 twins use f32. Points and vectors are array references; matrices are
flat row-major array references. Release codes are 0 through 3 as in the C API.
LDLT returns a hash reference with a (factorized matrix) and b (solution), leaving
the input arrays unchanged. work_len returns the work count; check_slices takes
array references and returns n on success.
The library computes linear elastic displacements, reactions and member forces.

=head1 FUNCTIONS

    frame_local_stiffness(e, a, i, l); frame_local_stiffness_f32
    frame_global_stiffness(e, a, i, start, end); frame_global_stiffness_f32
    truss_global_stiffness(e, a, start, end); truss_global_stiffness_f32
    frame_local_geometric_stiffness(n, l); frame_local_geometric_stiffness_f32
    frame_global_geometric_stiffness(n, start, end); frame_global_geometric_stiffness_f32
    fef_uniform(w, l); fef_uniform_f32
    fef_partial_uniform(w, a, b, l); fef_partial_uniform_f32
    fef_point(p, a, l); fef_point_f32
    fef_couple(m, a, l); fef_couple_f32
    ldlt_solve(a, b); ldlt_solve_f32
    work_len(n); work_len_f32
    check_slices(n, work, disp, react); check_slices_f32
    local_load(qx, qy, start, end); local_load_f32
    projected_load(qy, start, end); projected_load_f32
    released_local_stiffness(e, a, i, l, release); released_local_stiffness_f32
    timoshenko_local_stiffness(e, g, a, a_shear, i, l); timoshenko_local_stiffness_f32
    timoshenko_global_stiffness(e, g, a, a_shear, i, start, end); timoshenko_global_stiffness_f32
    released_fixed_end(l, fef, release); released_fixed_end_f32
    spring_local_stiffness(e, a, i, l, k1, k2); spring_local_stiffness_f32
    spring_fixed_end(e, i, l, k1, k2, fef); spring_fixed_end_f32

    frame_solve(frame, work, disp, react); frame_solve_f32
    member_end_forces(frame, disp, out); member_end_forces_f32
    frame_solve_with_axial(frame, axial, work, disp, react); frame_solve_with_axial_f32
    frame_solve_p_delta(frame, max_iter, tol, axial, work, disp, react); frame_solve_p_delta_f32
    frame_solve_prescribed(frame, prescribed, work, disp, react); frame_solve_prescribed_f32
    fef_thermal(e, a, i, alpha, dt, dt_grad, depth); fef_thermal_f32
    truss_solve(truss, work, disp, react); truss_solve_f32
    bar_forces(truss, disp, out); bar_forces_f32
    truss_solve_imposed(truss, strain, prescribed, work, disp, react); truss_solve_imposed_f32
    bar_forces_imposed(truss, strain, disp, out); bar_forces_imposed_f32
    fef_linear(w1, w2, a, b, l); fef_linear_f32
    fef_axial_uniform(n, l); fef_axial_uniform_f32
    fef_axial_point(p, a, l); fef_axial_point_f32
    section_forces(q, w, n, l, x); section_forces_f32
    section_deflection(d, e, i, w, l, x); section_deflection_f32
    section_forces_point(q, p, a, l, x); section_forces_point_f32
    section_forces_linear(q, w1, w2, a, b, l, x); section_forces_linear_f32
    section_forces_couple(q, m, a, l, x); section_forces_couple_f32
    section_deflection_point(d, e, i, p, a, l, x); section_deflection_point_f32
    section_deflection_couple(d, e, i, m, a, l, x); section_deflection_couple_f32
    section_deflection_linear(d, e, i, load, l, x); section_deflection_linear_f32

Models are hash references with nodes, bars or members, supports, loads and
(frame only) member_loads. Each value is an array of record arrays in the field
order of the C API: nodes [x,y], bars [start,end,e,area], members
[start,end,e,area,inertia,release], supports [node,fix_x,fix_y,fix_r,kx,ky,kr],
loads [node,fx,fy,m], member_loads [member,N1,V1,M1,N2,V2,M2]. Missing groups
are empty. Truss rotational fields must be zero. Indices start at zero.
Solvers update caller-owned flat work, disp and react arrays and return undef;
frame_solve_p_delta also updates axial and returns the iteration count.
Force recovery updates the flat out array and returns undef; member_end_forces
uses six entries per member. Slice lengths follow the C API. Partial buffers
can change on a core error. Distinct arguments must use distinct arrays.
Section forces return [N,V,M], deflections [u,v]; load is [w1,w2,a,b].

Stiffness functions return flat row-major arrays (36 entries, truss: 16).
Fixed-end functions return six entries; load projection returns two.

=head1 ERRORS

Nonzero C status throws a Math::RiceMath::Frame::Error subclass. See that
module for status, kind, field, reason, position and optional numeric details.
LibraryNotFound names RICEMATH_FRAME_LIB, the native filename and the archive URL.
The loader checks an explicit override, optional Alien::RiceMath, installed share
directories, optional FFI::CheckLib, system paths and the repository target/release
directory, in that order. A missing explicit override fails immediately.

=head1 LICENSE

MIT OR Apache-2.0

=cut
