package main;

use 5.020;
use strict;
use warnings;
use autodie qw(open close);

use File::Find qw(find);
use File::Spec;
use FindBin qw($Bin);

BEGIN {
    if ( !eval { require Test2::V0; 1 } ) {
        print "1..0 # SKIP Test2::V0 is not installed\n";
        exit 0;
    }
    Test2::V0->import;
}

# Given the distribution, when its manifest is read, then it lists every file exactly once.
my $dist = File::Spec->catdir( $Bin, '..' );
open my $manifest, '<', File::Spec->catfile( $dist, 'MANIFEST' );
my @listed = <$manifest>;
chomp @listed;
close $manifest;
my @actual;
find(
    {   no_chdir => 1,
        wanted   => sub {
            if ( -f $File::Find::name ) {
                push @actual, File::Spec->abs2rel( $File::Find::name, $dist );
            }
            return;
        },
    },
    $dist
);
is( [ sort @listed ], [ sort @actual ], 'MANIFEST lists every distribution file exactly once' );
for my $file (@listed) {
    ok( -f File::Spec->catfile( $dist, $file ), "manifest entry exists: $file" );
}

# Given Cargo.toml, when the module loads, then the distribution version matches the crate.
require Math::RiceMath::Frame;
open my $cargo, '<', File::Spec->catfile( $dist, '..', 'Cargo.toml' );
my ($version) = map { /^version\s*=\s*"([^"]+)"/msx ? $1 : () } <$cargo>;
close $cargo;
ok( defined $version, 'Cargo.toml declares a version' );
is( $Math::RiceMath::Frame::VERSION,          $version, 'Perl and Cargo versions match' );
is( scalar @Math::RiceMath::Frame::EXPORT_OK, 82,       'part three exports both precisions' );
done_testing;

1;
