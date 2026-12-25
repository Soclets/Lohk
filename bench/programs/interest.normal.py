# trace: D155, D254. The growing gold of `interest.normal.lohk`: Python's `decimal` set to decimal128's rules, then its `int`,
# rounded to a whole number each year, a tie to even, once more than 34 digits are in front of the point.
import decimal
from decimal import Decimal
decimal.setcontext(decimal.Context(prec=34, Emax=6144, Emin=-6143, rounding=decimal.ROUND_HALF_EVEN, clamp=1))
RATE = Decimal("1.05")
def run(n):
    savings = Decimal("100.00")
    year = 0
    while year < n:
        next = savings * RATE
        if next.adjusted() >= 34:
            break
        savings = next
        year += 1
    if year == n:
        return len(str(savings))
    sign, digits, exponent = savings.as_tuple()
    whole, places = int("".join(map(str, digits))) * 105, 10 ** (2 - exponent)
    while True:
        quotient, rest = divmod(whole, places)
        if 2 * rest > places or (2 * rest == places and quotient % 2):
            quotient += 1
        year += 1
        if year == n:
            return len(str(quotient))
        whole, places = quotient * 105, 100
