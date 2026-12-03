package Math::RiceMath::Frame::Error;
use 5.020;
use strict;
use warnings;
use overload q{""} => 'message', fallback => 1;
my @classes = qw(UnknownError InvalidInput Unstable NoValue NullPointer Panic UnknownError);

sub throw {
    my ( $class, $detail ) = @_;
    my $code  = $detail->code;
    my $kind  = $code & 255;
    my %error = (
        status    => $code,
        kind      => $kind,
        kind_name => Math::RiceMath::Frame::FFI::ffi()
            ->function( 'rm_frame_error_kind_name', ['sint32'], 'string' )
            ->call($code),
        field    => $detail->field,
        reason   => $detail->reason,
        position => $code >= 256 ? int( $code / 256 ) - 1 : undef
    );
    $error{$_} =~ s/\x00.*\z//msx for qw(field reason);
    my $bit = 1;
    for my $name (qw(expected found index expected_value found_value)) {
        $error{$name} = $detail->set & $bit ? $detail->$name : undef;
        $bit *= 2;
    }
    die bless \%error, $class . '::' . ( $classes[$kind] // 'UnknownError' );
}

sub message {
    my ($self) = @_;
    return $self->{message} // "$self->{kind_name}: $self->{field}: $self->{reason}";
}
for my $name (
    qw(status kind kind_name field reason position expected found index expected_value found_value))
{
    no strict 'refs';
    *{$name} = sub { return $_[0]->{$name}; };
}

package Math::RiceMath::Frame::Error::InvalidInput;
our @ISA = qw(Math::RiceMath::Frame::Error);

package Math::RiceMath::Frame::Error::Unstable;
our @ISA = qw(Math::RiceMath::Frame::Error);

package Math::RiceMath::Frame::Error::NoValue;
our @ISA = qw(Math::RiceMath::Frame::Error);

package Math::RiceMath::Frame::Error::NullPointer;
our @ISA = qw(Math::RiceMath::Frame::Error);

package Math::RiceMath::Frame::Error::Panic;
our @ISA = qw(Math::RiceMath::Frame::Error);

package Math::RiceMath::Frame::Error::UnknownError;
our @ISA = qw(Math::RiceMath::Frame::Error);

package Math::RiceMath::Frame::Error::LibraryNotFound;
our @ISA = qw(Math::RiceMath::Frame::Error);
1;
__END__
=head1 NAME

Math::RiceMath::Frame::Error - Structured errors from the C interface

=head1 DESCRIPTION

Errors stringify to their message. Accessors are status, kind, kind_name, field,
reason and position (zero based C argument, or undef). Numeric accessors expected,
found, index, expected_value and found_value return undef unless their detail bit
is set. throw constructs and throws the subclass for the C kind: InvalidInput,
Unstable, NoValue, NullPointer, Panic or UnknownError. LibraryNotFound reports
library discovery failure. Each exception owns its detail independently.

=cut
