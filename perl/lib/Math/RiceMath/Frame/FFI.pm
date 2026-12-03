package Math::RiceMath::Frame::FFI;
use 5.020;
use strict;
use warnings;
{

    package Math::RiceMath::Frame::FFI::Detail
        ;  ## no critic (Modules::ProhibitMultiplePackages) -- The binding owns its internal record.
    my @fields = qw(code set expected found index expected_value found_value field reason);

    sub size { return 208 }

    sub decode {
        my ( $class, $bytes ) = @_;
        my %self;
        @self{@fields} = unpack 'l< L< Q< Q< Q< d< d< Z32 Z128', pack 'C*', @{$bytes};
        return bless \%self, $class;
    }
    for my $name (@fields) {
        no strict 'refs'
            ; ## no critic (TestingAndDebugging::ProhibitNoStrict) -- Accessors are generated from one list.
        *{$name} = sub { return $_[0]{$name} };
    }

}
use Carp           qw(croak);
use File::Basename qw(dirname);
use File::Spec;
use Math::RiceMath::Frame::Error;
my $ffi;
my %arguments;

sub arguments {
    my ( $name, $args ) = @_;
    return $arguments{$name} //= [ split /[ ]/msx, $args ];
}

sub ffi {
    return $ffi if $ffi;
    require FFI::Platypus;
    FFI::Platypus->VERSION('2.00');
    my $root = File::Spec->rel2abs( dirname(__FILE__) );
    $root = dirname($root) for 1 .. 5;
    my $default = File::Spec->catfile( $root, 'target', 'release',
        'libricemath_frame_capi.' . ( $^O eq 'darwin' ? 'dylib' : 'so' ) );
    my $path = $ENV{RICEMATH_FRAME_LIB} // $default;
    if ( !-f $path ) {
        croak bless { message => "C library missing: RICEMATH_FRAME_LIB=$path; default=$default" },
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
    my $fun      = $api->function( $cname, [ @types, @out_type, 'uint8[208]' ], 'sint32' );
    return sub {
        my @args = @_;
        croak "wrong argument count for $name\n" if @args != @names;
        for my $j ( 0 .. $#names ) {
            my $w = $width{ $names[$j] };
            croak "$names[$j] must have $w values\n"
                if $w
                && ( ref( $args[$j] ) ne 'ARRAY' || @{ $args[$j] } != $w );
        }
        if ( $name =~ /\Acheck_slices/msx ) {
            @args = ( $args[0], map { scalar @{$_} } @args[ 1 .. 3 ] );
        }
        my $linear = $name =~ /\Aldlt_solve/msx;
        my ( $matrix, $rhs );
        if ($linear) {
            ( $matrix, $rhs ) = map { [ @{$_} ] } @args;
            @args = ( $matrix, scalar @{$matrix}, $rhs, scalar @{$rhs} );
        }
        my $out    = $count ? 0 : [ (0) x $length ];
        my $bytes  = [ (0) x Math::RiceMath::Frame::FFI::Detail->size ];
        my $status = $fun->call( @args, ( $length ? ( $count ? \$out : $out ) : () ), $bytes );
        Math::RiceMath::Frame::Error->throw( Math::RiceMath::Frame::FFI::Detail->decode($bytes) )
            if $status;
        return $linear ? { a => $matrix, b => $rhs } : $out;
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
