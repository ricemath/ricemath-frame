package main;
use 5.020;
use strict;
use warnings;
use Test2::V0;
use Math::RiceMath::Frame;

# Given the public model API, when loaded, then validation is available without loading FFI.
for my $kind (qw(truss frame)) {
    ok( Math::RiceMath::Frame->can( $kind . '_check' ), 'model check export' );
}

# Given a native library, when a model has no stiffness, then check validates without solving.
SKIP: {
    skip 'native C library required', 8 if !length( $ENV{RICEMATH_FRAME_LIB} // q{} );
    for my $kind (qw(truss frame)) {
        my $call  = Math::RiceMath::Frame->can( $kind . '_check' );
        my $model = { nodes => [ [ 0, 0 ] ] };
        is( $call->($model), undef,                     'unrestrained model is valid' );
        is( $model,          { nodes => [ [ 0, 0 ] ] }, 'validation preserves model' );
        my $error = dies { $call->( { nodes => [ [ 0, 0 ] ], loads => [ [ 1, 0, 0, 0 ] ] } ) };
        isa_ok( $error, ['Math::RiceMath::Frame::Error::InvalidInput'] );
        is( $error->field, 'loads', 'invalid load node retains core field' );
    }
}
done_testing;
1;
