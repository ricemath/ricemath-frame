package main;
use 5.020;
use strict;
use warnings;
use autodie qw(open close);
use Test2::V0;
use File::Spec;
use File::Temp qw(tempdir);
use version;
use Math::RiceMath::Frame qw(work_len fef_uniform local_load);

# Given a CPAN version, when parsed strictly, then it is the release version.
ok( version::is_strict($Math::RiceMath::Frame::VERSION), 'strict CPAN version' );
is( $Math::RiceMath::Frame::VERSION, 'v0.1.1', 'release version' );

# Given each platform, when names are selected, then native suffixes and order agree.
is( [ Math::RiceMath::Frame::_library_names('MSWin32') ],
    [qw(ricemath_frame_capi.dll libricemath_frame_capi.dll)],
    'Windows names'
);
is( [ Math::RiceMath::Frame::_library_names('darwin') ],
    ['libricemath_frame_capi.dylib'],
    'macOS name'
);
is( [ Math::RiceMath::Frame::_library_names('linux') ],
    ['libricemath_frame_capi.so'],
    'Linux name'
);

# Given an explicit override, when discovery runs, then it wins or fails immediately.
{
    my $dir = tempdir( CLEANUP => 1 );
    local $ENV{RICEMATH_FRAME_LIB} = File::Spec->catfile( $dir, 'native' );
    my $error = dies { Math::RiceMath::Frame::_library_path() };
    isa_ok( $error, ['Math::RiceMath::Frame::Error::LibraryNotFound'] );
    like( "$error", qr/RICEMATH_FRAME_LIB/msx, 'override named' );
    like(
        "$error",
        qr{https://github[.]com/ricemath/ricemath-frame/releases}msx,
        'prebuilt archives named'
    );
    open my $native, '>', $ENV{RICEMATH_FRAME_LIB};
    close $native;
    is( Math::RiceMath::Frame::_library_path(), $ENV{RICEMATH_FRAME_LIB}, 'override wins' );
}

# Given an installed share directory, when searched, then the existing library is returned.
{
    my $dir    = tempdir( CLEANUP => 1 );
    my ($name) = Math::RiceMath::Frame::_library_names($^O);
    my $path   = File::Spec->catfile( $dir, $name );
    open my $native, '>', $path;
    close $native;
    is( Math::RiceMath::Frame::_find_library( [$dir], [$name] ),    $path, 'directory scan' );
    is( Math::RiceMath::Frame::_find_library( [$dir], ['absent'] ), undef, 'missing scan' );
}

# Given a native installation, when public functions run, then core results are returned.
my $path = eval { Math::RiceMath::Frame::_library_path() };
SKIP: {
    skip 'native C library is not installed', 3 if !defined $path;
    is( work_len(3),                            12,          'work count' );
    is( fef_uniform( 0, 1 ),                    [ (0) x 6 ], 'zero uniform load' );
    is( local_load( 2, 3, [ 0, 0 ], [ 1, 0 ] ), [ 2, 3 ],    'local projection' );
}
note('Install a native C archive or set RICEMATH_FRAME_LIB for live FFI checks') if !defined $path;
done_testing;
1;
