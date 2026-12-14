package main;
use 5.020;
use strict;
use warnings;
use Carp       qw(croak);
use autodie    qw(open close);
use File::Copy qw(copy);
use File::Find qw(find);
use File::Path qw(make_path);
use File::Spec;
use File::Temp qw(tempdir);
use FindBin    qw($Bin);
use Test2::V0;

plan( skip_all => 'repository checkout required' )
    if !-e File::Spec->catfile( $Bin, '..', '..', '.git' );

# Given a copy of the distribution outside the tree, when it is built, then distcheck and dist work.
my @found = grep { -x File::Spec->catfile( $_, q{make} ) } File::Spec->path;
skip_all(q{make is not installed}) if !@found;
my $src = File::Spec->catdir( $Bin, '..' );
my $tmp = tempdir( CLEANUP => 1 );
my $dir = File::Spec->catdir( $tmp, 'perl' );
find(
    {   no_chdir => 1,
        wanted   => sub {
            my $rel = File::Spec->abs2rel( $File::Find::name, $src );
            my $to  = File::Spec->catfile( $dir, $rel );
            if ( -d $File::Find::name ) { make_path($to) }
            else { copy( $File::Find::name, $to ) or croak "copy failed: $!" }
            return;
        },
    },
    $src
);

sub run_in {
    my (@command) = @_;
    my $pid = fork;
    croak 'fork failed' if !defined $pid;
    if ( !$pid ) {
        chdir $dir or exit 126;
        open STDOUT, '>', File::Spec->devnull;
        open STDERR, '>', File::Spec->devnull;
        exec @command or exit 127;
    }
    waitpid $pid, 0;
    return $?;
}
is( run_in( $^X, 'Makefile.PL' ), 0, 'perl Makefile.PL works' );
is( run_in(qw(make distcheck)),   0, 'make distcheck works' );
is( run_in(qw(make dist)),        0, 'make dist works' );
my @tar = glob File::Spec->catfile( $dir, '*.tar.gz' );
is( scalar @tar, 1, 'make dist made one tarball' );
done_testing;

1;
