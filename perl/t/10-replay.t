package main;
use 5.020;
use strict;
use warnings;
use Carp    qw(croak);
use FindBin qw($Bin);
use lib "$Bin/lib";
use Test2::V0;
use IPC::Open3 qw(open3);
use Symbol     qw(gensym);

croak 'RICEMATH_FRAME_RESULTS must name the Rust fixture results file'
    if !defined $ENV{RICEMATH_FRAME_RESULTS} || !length $ENV{RICEMATH_FRAME_RESULTS};
require Replay;

# Given an unset environment variable, when the test starts, then it names the missing input.
{
    local %ENV = %ENV;
    delete $ENV{RICEMATH_FRAME_RESULTS};
    my $error  = gensym;
    my $pid    = open3( undef, my $output, $error, $^X, '-Iperl/lib', "$Bin/10-replay.t" );
    my $stderr = do { local $/ = undef; <$error> };
    close $error  or croak 'cannot close child stderr';
    close $output or croak 'cannot close child stdout';
    waitpid $pid, 0;
    isnt( $?, 0, 'missing environment fails' );
    like( $stderr, qr/RICEMATH_FRAME_RESULTS/msx, 'missing environment diagnostic names variable' );
}

# Given signed zero in either precision, when packed, then the sign bit survives.
is( Replay::bits( Replay::number('8000000000000000'), 'f64' ),
    '8000000000000000', 'f64 signed zero bits' );
is( Replay::bits( Replay::number('8000000000000000'), 'f32' ), '80000000', 'f32 signed zero bits' );

# Given C slice lengths, when comparing status, then Rust argument positions are used.
is( Replay::core_status( 'truss_solve_imposed', 4 * 256 + 1 ),
    3 * 256 + 1,
    'prescribed position excludes C strain length'
);
is( Replay::core_status( 'truss_solve_imposed', 2 * 256 + 1 ),
    2 * 256 + 1,
    'strain position stays unchanged'
);
is( Replay::core_status( 'frame_solve_p_delta', 6 * 256 + 1 ),
    5 * 256 + 1,
    'P-delta preserves scalar positions before slices'
);
is( Replay::core_status( 'truss_solve_imposed', 2 ), 2, 'unpositioned status stays unchanged' );
is( Replay::core_status( 'ldlt_solve', 4 * 256 + 1 ),
    4 * 256 + 1,
    'nonmodel status stays unchanged'
);

is( Replay::core_status( 'truss_solve_imposed', 256 + 1 ),
    256 + 1, 'model argument position stays unchanged' );
is( Replay::core_status( 'frame_solve_p_delta', 3 * 256 + 1 ),
    3 * 256 + 1,
    'P-delta tolerance position stays unchanged'
);
like(
    dies { Replay::core_status( 'truss_solve_imposed', 3 * 256 + 1 ) },
    qr/unexpected[ ]C[ ]length[ ]argument[ ]error/msx,
    'unexpected length errors fail replay'
);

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
