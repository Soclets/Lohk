# trace: D155, D159. The fixed set's `HugeDecimal` rows in Python's `decimal`, with room for every digit, so nothing is
# ever rounded (an inexact step would stop it), line for line as `bignum.hugedecimal.lohk`.
import decimal
from decimal import Decimal
decimal.setcontext(decimal.Context(prec=decimal.MAX_PREC, Emax=decimal.MAX_EMAX, Emin=decimal.MIN_EMIN, traps=[decimal.Inexact, decimal.Overflow, decimal.InvalidOperation]))

def operands(digits):
    top = Decimal(10) ** digits - 1
    return [(top // 7) / 100, (top // 13) / 100]

def checksum(value):
    return int((value % 1000003).to_integral_value(rounding=decimal.ROUND_FLOOR))

def adding(digits, rounds):
    a, b = operands(digits)
    for _ in range(rounds):
        total = a + b
        a = b
        b = total - a
    return checksum(a)

def multiplying(digits, rounds):
    pair = operands(digits)
    product = Decimal(0)
    for _ in range(rounds):
        product = pair[0] * pair[1]
    return checksum(product)

def dividing(digits, rounds):
    pair = operands(digits)
    product = pair[0] * pair[1]
    quotient = Decimal(0)
    for _ in range(rounds):
        quotient = product / pair[1]
    return checksum(quotient)

def powers(digits, rounds):
    rate = Decimal("1.07")
    exponent = digits // 2 + 1
    power = Decimal(0)
    for _ in range(rounds):
        power = rate ** exponent
    return checksum(power * 1000000)

def showing(digits, rounds):
    pair = operands(digits)
    total = 0
    for _ in range(rounds):
        total = total + len(str(pair[0]))
    return total

def run(row):
    operation = row // 100000
    digits = row % 100000
    light = 600000000 // (digits + 300)
    heavy = 1000000000 // (digits * digits // 16 + digits * 4 + 200)
    if operation == 1:
        return adding(digits, light)
    elif operation == 2:
        return multiplying(digits, heavy)
    elif operation == 3:
        return dividing(digits, heavy)
    elif operation == 4:
        return powers(digits, heavy)
    return showing(digits, heavy)
