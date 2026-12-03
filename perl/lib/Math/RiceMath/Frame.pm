package Math::RiceMath::Frame;

use 5.020;
use strict;
use warnings;

our $VERSION   = '0.1.0';
our @EXPORT_OK = ();

1;

__END__

=head1 NAME

Math::RiceMath::Frame - Linear elastic plane frame and truss mechanics

=head1 SYNOPSIS

    use Math::RiceMath::Frame;

=head1 DESCRIPTION

This distribution binds the RiceMath Frame C library with FFI::Platypus.
It provides the distribution skeleton; functions are added in later parts.
The library computes linear elastic displacements, reactions and member forces.
It does not assess member adequacy.

=head1 LICENSE

MIT OR Apache-2.0

=cut
