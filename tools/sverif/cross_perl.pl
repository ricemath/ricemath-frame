# Fresh SVERIF calls through the public Perl binding; no reference calculations.
use strict;
use warnings;
use lib 'perl/lib';
use JSON::PP;
use Math::RiceMath::Frame;
$| = 1;
sub decode {
    my ($x) = @_;
    return [ map { decode($_) } @{$x} ] if ref $x eq 'ARRAY';
    return { map { $_ => decode($x->{$_}) } keys %{$x} } if ref $x eq 'HASH';
    return unpack 'd<', pack 'Q<', $x;
}
sub encode {
    my ($x) = @_;
    return [ map { encode($_) } @{$x} ] if ref $x eq 'ARRAY';
    return undef if !defined $x;
    return q{} . unpack 'Q<', pack 'd<', $x;
}
while (my $line = <STDIN>) {
    my $call = decode_json($line);
    my $args = decode($call->{Args});
    if (ref $args->[0] eq 'HASH') {
        for my $group (qw(supports loads member_loads)) {
            $args->[0]{$group} = [ map { [ map { ref $_ eq 'ARRAY' ? @{$_} : $_ } @{$_} ] } @{$args->[0]{$group} // []} ];
        }
    }
    my $fn = Math::RiceMath::Frame->can($call->{Name}) or die "unknown function";
    my $reply;
    eval { $reply = { result => encode($fn->(@{$args})), args => [map { ref $_ eq 'ARRAY' ? encode($_) : undef } @{$args}] }; 1 } or do {
        my $error = $@;
        die $error if !ref $error;
        my @names = (q{}, 'InvalidInputError', 'UnstableError', 'NoValueError');
        $reply = {error => $names[$error->kind] // die 'unknown error'};
    };
    print encode_json($reply), "\n";
}
