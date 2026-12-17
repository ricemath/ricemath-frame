package main;
use 5.020;
use strict;
use warnings;
use autodie qw(open close);
use File::Spec;
use FindBin qw($Bin);
use lib "$Bin/lib";
use Test2::V0;
use Math::RiceMath::Frame;
require Replay;

plan( skip_all => 'repository results required' )
    if !-e File::Spec->catfile( $Bin, '..', '..', '.git' )
    && !length( $ENV{RICEMATH_FRAME_RESULTS} // q{} );

# The file holds the Rust results, as made by ada/tests/gen_inclined_band_vectors.rs.
my %rust;
open my $handle, '<', File::Spec->catfile( $Bin, 'inclined_band.tsv' );
while ( my $line = <$handle> ) {
    chomp $line;
    my ( $type, $name, $bits ) = split /\t/msx, $line;
    $rust{$type}{$name} = [ split /,/msx, $bits ];
}
close $handle;

sub call {
    my ( $name, $type, @args ) = @_;
    my $full = $name . ( $type eq 'f32' ? '_f32' : q{} );
    return Math::RiceMath::Frame->can($full)->(@args);
}

sub same {
    my ( $type, $name, $got ) = @_;
    my @want = @{ $rust{$type}{$name} };
    my @bits = map { sprintf '%016s', Replay::bits( $_, $type ) } @{$got};
    is( \@bits, \@want, "$type $name has the Rust bits" );
    return;
}

sub values_of {
    my ( $type, $name ) = @_;
    return [ map { Replay::number( $type eq 'f32' ? substr( $_, 8 ) : $_ ) }
            @{ $rust{$type}{$name} } ];
}

# Given the Rust inputs, when Perl calls both precisions, then every result has the Rust bits.
for my $type (qw(f64 f32)) {
    my $matrix = values_of( $type, 'matrix' );
    my $load   = values_of( $type, 'load' );
    my @axes   = ( 0.6, 0.8 );
    same( $type, 'rotation', call( 'inclined_rotation', $type, @axes ) );
    my $held = call( 'inclined_restrain', $type, $matrix, $load, 1, @axes );
    same( $type, 'restrain_k', $held->{k} );
    same( $type, 'restrain_f', $held->{f} );
    same( $type, 'restore',    call( 'inclined_restore', $type, $load, 1, @axes ) );
    my $width = call( 'half_bandwidth', $type, $matrix, 6 );
    is( $width, 2, "$type half bandwidth" );
    my $band = call( 'band_from_dense', $type, $matrix, 6, $width );
    same( $type, 'band', $band );
    my $solved = call( 'band_ldlt_solve', $type, $band, $width, $load );
    same( $type, 'factors',  $solved->{band} );
    same( $type, 'solution', $solved->{b} );

    # Given bad inputs, when called, then the C error is thrown.
    my $error = dies { call( 'inclined_rotation', $type, 1, 1 ) };
    is( $error->field, 'cos', "$type bad axes name the field" );
    $error = dies { call( 'inclined_restore', $type, $load, 2, @axes ) };
    is( $error->field, 'node', "$type bad node names the field" );
    $error = dies { call( 'band_ldlt_solve', $type, [ 1, 0, 1, 1 ], 1, [ 1, 1 ] ) };
    isa_ok( $error, ['Math::RiceMath::Frame::Error::Unstable'], "$type mechanism" );
    like( dies { call( 'half_bandwidth', $type, $matrix ) },
        qr/wrong[ ]argument[ ]count/msx, "$type argument count" );
}
done_testing;

1;
