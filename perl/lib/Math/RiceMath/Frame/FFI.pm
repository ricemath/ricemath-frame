package Math::RiceMath::Frame::FFI::Detail;
use 5.020;
use strict;
use warnings;
use FFI::Platypus::Record;
record_layout_1(
    sint32        => 'code',
    uint32        => 'set',
    uint64        => 'expected',
    uint64        => 'found',
    uint64        => 'index',
    double        => 'expected_value',
    double        => 'found_value',
    'string(32)'  => 'field',
    'string(128)' => 'reason',
);

package Math::RiceMath::Frame::FFI;
use File::Basename qw(dirname);
use File::Spec;
use FFI::Platypus 2.00;
use Math::RiceMath::Frame::Error;
my $ffi;
my %arguments;

sub arguments {
    my ( $name, $args ) = @_;
    $arguments{$name} = [ split /[ ]/msx, $args ] if defined $args;
    return $arguments{$name};
}

sub ffi {
    return $ffi if $ffi;
    my $root = File::Spec->rel2abs( dirname(__FILE__) );
    $root = dirname($root) for 1 .. 5;
    my $default = File::Spec->catfile( $root, 'target', 'release',
        'libricemath_frame_capi.' . ( $^O eq 'darwin' ? 'dylib' : 'so' ) );
    my $path = $ENV{RICEMATH_FRAME_LIB} // $default;
    if ( !-f $path ) {
        die bless { message => "C library missing: RICEMATH_FRAME_LIB=$path; default=$default" },
            'Math::RiceMath::Frame::Error::LibraryNotFound';
    }
    $ffi = FFI::Platypus->new( api => 2 );
    $ffi->lib($path);
    return $ffi;
}

sub binding {
    my ( $name, $cname, $names, $length, $single ) = @_;
    my $api   = ffi();
    my $float = $single ? 'float' : 'double';
    my @names = split /[ ]/msx, $names;
    my %width = ( start => 2, end => 2, fef => 6 );
    my $count = $name =~ /\A(?:work_len|check_slices)/msx;
    my @types = map {
              $count          ? 'size_t'
            : $_ eq 'release' ? 'sint32'
            : $width{$_}      ? "$float\[$width{$_}]"
            : $float
    } @names;
    @types = ( "$float\[\]", 'size_t', "$float\[\]", 'size_t' ) if $name =~ /\Aldlt_solve/msx;
    my @out_type = $length ? ( $count ? 'size_t*' : "$float\[$length]" ) : ();
    my $fun      = $api->function( $cname,
        [ @types, @out_type, 'record(Math::RiceMath::Frame::FFI::Detail)*' ], 'sint32' );
    return sub {
        my @args = @_;
        die "wrong argument count for $name\n" if @args != @names;
        for my $j ( 0 .. $#names ) {
            my $w = $width{ $names[$j] };
            die "$names[$j] must have $w values\n"
                if $w
                && ( ref( $args[$j] ) ne 'ARRAY' || @{ $args[$j] } != $w );
        }
        if ( $name =~ /\Acheck_slices/msx ) {
            @args = ( $args[0], map { scalar @{$_} } @args[ 1 .. 3 ] );
        }
        my $linear = $name =~ /\Aldlt_solve/msx;
        my ( $a, $b );
        if ($linear) {
            ( $a, $b ) = map { [ @{$_} ] } @args;
            @args = ( $a, scalar @{$a}, $b, scalar @{$b} );
        }
        my $out    = $count ? 0 : [ (0) x $length ];
        my $detail = Math::RiceMath::Frame::FFI::Detail->new;
        my $status = $fun->call( @args, ( $length ? ( $count ? \$out : $out ) : () ), $detail );
        Math::RiceMath::Frame::Error->throw($detail) if $status;
        return $linear ? { a => $a, b => $b } : $out;
    };
}
1;
__END__
=head1 NAME

Math::RiceMath::Frame::FFI - Internal stateless C binding factory

=head1 DESCRIPTION

Uses RICEMATH_FRAME_LIB when set, otherwise the repository target/release shared
library. Each invocation owns its output buffers and C error detail record.

=cut
