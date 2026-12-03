package main;
use 5.020;
use strict;
use warnings;
use Carp qw(croak);
use FindBin qw($Bin);
use lib "$Bin/lib";
use Test2::V0;

croak 'RICEMATH_FRAME_RESULTS must name the Rust fixture results file'
    if !defined $ENV{RICEMATH_FRAME_RESULTS} || !length $ENV{RICEMATH_FRAME_RESULTS};
require Replay;

# Given Rust records, when every row calls the public API, then status, bits and field agree.
my $report = Replay::run( $ENV{RICEMATH_FRAME_RESULTS} );
note($_) for @{ $report->{messages} };
note("replayed $report->{count} rows; END $report->{end}; $report->{differences} differences");
is( $report->{differences}, 0, 'every R line has equal status, bits and detail field' );

# Given the complete stream, when counted, then END and both-precision coverage agree.
is( $report->{count}, $report->{end}, 'R count equals END' );
for my $name ( Replay::names() ) {
    for my $type (qw(f64 f32)) {
        ok( $report->{seen}{"$type:$name"}, "$type $name has a record" );
    }
}
done_testing;
1;
