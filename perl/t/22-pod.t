package main;
use 5.020;
use strict;
use warnings;
use autodie    qw(open close);
use File::Find qw(find);
use File::Spec;
use File::Temp qw(tempfile);
use FindBin    qw($Bin);
use Pod::Checker;
use Test2::V0;
use Math::RiceMath::Frame;

my $dist = File::Spec->catdir( $Bin,  '..' );
my $lib  = File::Spec->catdir( $dist, 'lib' );

sub slurp {
    my ($file) = @_;
    open my $handle, '<', $file;
    my $text = do { local $/ = undef; <$handle> };
    close $handle;
    return $text;
}

# Given every module, when POD is parsed, then it has no errors or warnings.
my @modules;
find(
    {   no_chdir => 1,
        wanted   => sub {
            push @modules, $File::Find::name if -f $_ && /[.]pm\z/msx;
            return;
        },
    },
    $lib
);
ok( scalar @modules, 'distribution contains modules' );
for my $file ( sort @modules ) {
    my $checker = Pod::Checker->new( -warnings => 2 );
    $checker->parse_from_file( $file, File::Spec->devnull );
    is( $checker->num_errors,   0, "$file has zero POD errors" );
    is( $checker->num_warnings, 0, "$file has zero POD warnings" );
}

# Given the main POD, when sections are read, then all CPAN sections occur in order.
my $text = slurp( File::Spec->catfile( $lib, qw(Math RiceMath Frame.pm) ) );
my ($pod) = $text =~ /__END__\n(.*)\z/msx;
$pod //= q{};
my @headings = $pod =~ /^=head1[ ]([^\n]+)$/mgx;
is( \@headings,
    [   'NAME',                      'VERSION',  'SYNOPSIS',  'DESCRIPTION',
        'INSTALLATION',              'EXPORTS',  'FUNCTIONS', 'ERRORS',
        'NUMBER TYPES AND ACCURACY', 'SEE ALSO', 'SUPPORT',   'AUTHOR',
        'COPYRIGHT AND LICENSE'
    ],
    'the 13 required sections appear in order'
);
like( $pod, qr{https://justanyone[.]com}msx, 'author home page is present' );

# Given exports, when function entries are read, then each has nonempty POD.
my %entries = $pod =~ /^=head2[ ](\w+)\n(.*?)(?=^=head[12][ ]|^=cut|\z)/msgx;
for my $name (@Math::RiceMath::Frame::EXPORT_OK) {
    like( $entries{$name} // q{}, qr/\S/msx, "$name has a documented head2 entry" );
}

# Given the synopsis, when extracted and run, then it prints computed results.
my ($synopsis) = $pod =~ /^=head1[ ]SYNOPSIS\n(.*?)(?=^=head1[ ]|\z)/msx;
my @code       = ( $synopsis // q{} ) =~ /^(?:[ ]{4}|\t)(.*)$/mgx;
my $code       = join "\n", @code;
like( $code, qr/use[ ]strict;/msx,   'synopsis enables strict' );
like( $code, qr/use[ ]warnings;/msx, 'synopsis enables warnings' );
my @calls = grep { $code =~ /\b\Q$_\E[ ]*\(/msx } @Math::RiceMath::Frame::EXPORT_OK;
ok( scalar @calls >= 2, 'synopsis calls at least two public functions' );
unlike( $code, qr/\$VERSION/msx, 'synopsis does not just print VERSION' );
my $path    = eval { Math::RiceMath::Frame::library_path() };
my $missing = $@;
SKIP: {
    skip 'native C library is not installed', 2
        if !defined $path
        && !length( $ENV{RICEMATH_FRAME_LIB} // q{} )
        && ref $missing
        && $missing->isa('Math::RiceMath::Frame::Error::LibraryNotFound');
    my ( $script, $filename ) = tempfile( SUFFIX => '.pl', UNLINK => 1 );
    print {$script} $code, "\n";
    close $script;
    open my $child, '-|', $^X, "-I$lib", $filename;
    my $output = do { local $/ = undef; <$child> };
    {
        no autodie qw(close);
        my $success = close $child;
        ok( $success, 'extracted synopsis exits zero' );
    }
    like( $output // q{}, qr/\S/msx, 'extracted synopsis prints results' );
}

# Given Changes, when its version is read, then it includes the current release.
my $changes = File::Spec->catfile( $dist, 'Changes' );
ok( -f $changes, 'Changes exists' );
my $version = $Math::RiceMath::Frame::VERSION;
$version =~ s/\Av//msx;
like( slurp($changes), qr/(?<![\w.])v?\Q$version\E(?![\w.])/msx, 'Changes names this version' );
done_testing;
1;
