package Math::RiceMath::Frame;

use 5.020;
use strict;
use warnings;

our $VERSION = '0.1.0';
use Exporter 'import';
use Math::RiceMath::Frame::FFI;
our @EXPORT_OK;
my @functions = (
    [ 'frame_local_stiffness',            'e a i l',                   36 ],
    [ 'frame_global_stiffness',           'e a i start end',           36 ],
    [ 'truss_global_stiffness',           'e a start end',             16 ],
    [ 'frame_local_geometric_stiffness',  'n l',                       36 ],
    [ 'frame_global_geometric_stiffness', 'n start end',               36 ],
    [ 'fef_uniform',                      'w l',                       6 ],
    [ 'fef_partial_uniform',              'w a b l',                   6 ],
    [ 'fef_point',                        'p a l',                     6 ],
    [ 'fef_couple',                       'm a l',                     6 ],
    [ 'ldlt_solve',                       'a b',                       0 ],
    [ 'work_len',                         'n',                         1 ],
    [ 'check_slices',                     'n work disp react',         1 ],
    [ 'local_load',                       'qx qy start end',           2 ],
    [ 'projected_load',                   'qy start end',              2 ],
    [ 'released_local_stiffness',         'e a i l release',           36 ],
    [ 'timoshenko_local_stiffness',       'e g a a_shear i l',         36 ],
    [ 'timoshenko_global_stiffness',      'e g a a_shear i start end', 36 ],
    [ 'released_fixed_end',               'l fef release',             6 ],
    [ 'spring_local_stiffness',           'e a i l k1 k2',             36 ],
    [ 'spring_fixed_end',                 'e i l k1 k2 fef',           6 ],
);

for my $row (@functions) {
    my ( $base, $args, $length ) = @{$row};
    for my $single ( 0, 1 ) {
        my $name  = $base . ( $single ? '_f32' : q{} );
        my $cname = 'rm_frame_' . ( $base eq 'work_len' ? $base : $name );
        push @EXPORT_OK, $name;
        Math::RiceMath::Frame::FFI::arguments( $name, $args );
        my $call;
        no strict 'refs';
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

=head1 SYNOPSIS

    use Math::RiceMath::Frame;

=head1 DESCRIPTION

This distribution binds the RiceMath Frame C library with FFI::Platypus.
Functions are optionally imported by name. Floating arguments default to f64;
the _f32 twins use f32. Points and vectors are array references; matrices are
flat row-major array references. Release codes are 0 through 3 as in the C API.
LDLT returns a hash reference with a (factorized matrix) and b (solution), leaving
the input arrays unchanged. work_len returns the work count; check_slices takes
array references and returns n on success. No function assesses member adequacy.
The library computes linear elastic displacements, reactions and member forces.
It does not assess member adequacy.

=over

=item frame_local_stiffness(e, a, i, l), frame_local_stiffness_f32

Returns 36 values in an array reference.

=item frame_global_stiffness(e, a, i, start, end), frame_global_stiffness_f32

Returns 36 values in an array reference.

=item truss_global_stiffness(e, a, start, end), truss_global_stiffness_f32

Returns 16 values in an array reference.

=item frame_local_geometric_stiffness(n, l), frame_local_geometric_stiffness_f32

Returns 36 values in an array reference.

=item frame_global_geometric_stiffness(n, start, end), frame_global_geometric_stiffness_f32

Returns 36 values in an array reference.

=item fef_uniform(w, l), fef_uniform_f32

Returns 6 values in an array reference.

=item fef_partial_uniform(w, a, b, l), fef_partial_uniform_f32

Returns 6 values in an array reference.

=item fef_point(p, a, l), fef_point_f32

Returns 6 values in an array reference.

=item fef_couple(m, a, l), fef_couple_f32

Returns 6 values in an array reference.

=item ldlt_solve(a, b), ldlt_solve_f32

Returns the LDLT factor and solution.

=item work_len(n), work_len_f32

Returns the checked count.

=item check_slices(n, work, disp, react), check_slices_f32

Returns the checked count.

=item local_load(qx, qy, start, end), local_load_f32

Returns 2 values in an array reference.

=item projected_load(qy, start, end), projected_load_f32

Returns 2 values in an array reference.

=item released_local_stiffness(e, a, i, l, release), released_local_stiffness_f32

Returns 36 values in an array reference.

=item timoshenko_local_stiffness(e, g, a, a_shear, i, l), timoshenko_local_stiffness_f32

Returns 36 values in an array reference.

=item timoshenko_global_stiffness(e, g, a, a_shear, i, start, end), timoshenko_global_stiffness_f32

Returns 36 values in an array reference.

=item released_fixed_end(l, fef, release), released_fixed_end_f32

Returns 6 values in an array reference.

=item spring_local_stiffness(e, a, i, l, k1, k2), spring_local_stiffness_f32

Returns 36 values in an array reference.

=item spring_fixed_end(e, i, l, k1, k2, fef), spring_fixed_end_f32

Returns 6 values in an array reference.

=back

=head1 ERRORS

Nonzero C status throws a Math::RiceMath::Frame::Error subclass. See that
module for status, kind, field, reason, position and optional numeric details.
LibraryNotFound names the environment path and the repository fallback.

=head1 LICENSE

MIT OR Apache-2.0

=cut
