# trace: D155, D159. The fixed set's `Decimal` rows in Python's `decimal`, set to decimal128's rules, line for line
# as `bignum.decimal.lohk`.
import decimal
from decimal import Decimal
decimal.setcontext(decimal.Context(prec=34, Emax=6144, Emin=-6143, rounding=decimal.ROUND_HALF_EVEN, clamp=1))

def operands(digits):
    top = Decimal(10) ** digits - 1
    return [(top // 7) / 100, (top // 13) / 100]

def checksum(value):
    return int((value % 1000003).to_integral_value(rounding=decimal.ROUND_FLOOR))

def leading(value, magnitude):
    return int((value / Decimal(10) ** max(magnitude - 15, 0)).to_integral_value(rounding=decimal.ROUND_FLOOR))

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
    return leading(product, 2 * (digits - 2))

def dividing(digits, rounds):
    pair = operands(digits)
    quotient = Decimal(0)
    for _ in range(rounds):
        quotient = pair[0] / pair[1]
    return checksum(quotient * 1000000)

def powers(digits, rounds):
    pair = operands(digits)
    power = Decimal(0)
    for _ in range(rounds):
        power = pair[0] ** 7
    return leading(power, 7 * (digits - 2))

def showing(digits, rounds):
    pair = operands(digits)
    total = 0
    for _ in range(rounds):
        total = total + len(str(pair[0]))
    return total

def run(row):
    operation = row // 100000
    digits = row % 100000
    rounds = 1000000
    if operation == 1:
        return adding(digits, rounds)
    elif operation == 2:
        return multiplying(digits, rounds)
    elif operation == 3:
        return dividing(digits, rounds)
    elif operation == 4:
        return powers(digits, rounds)
    return showing(digits, rounds)
