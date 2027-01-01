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
done_testing;
1;
