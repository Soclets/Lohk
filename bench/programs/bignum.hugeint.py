# trace: D155, D188. The fixed set's `HugeInt` rows in Python's `int`, line for line as `bignum.hugeint.lohk`.
def operands(digits):
    top = 10 ** digits - 1
    return [top // 7, top // 13]

def adding(digits, rounds):
    a, b = operands(digits)
    for _ in range(rounds):
        total = a + b
        a = b
        b = total - a
    return a % 1000003

def multiplying(digits, rounds):
    pair = operands(digits)
    product = 0
    for _ in range(rounds):
        product = pair[0] * pair[1]
    return product % 1000003

def dividing(digits, rounds):
    pair = operands(digits)
    product = pair[0] * pair[1] + 12345
    quotient = 0
    for _ in range(rounds):
        quotient = product // pair[1]
    return quotient % 1000003

def powers(digits, rounds):
    exponent = digits * 2 + 1
    power = 0
    for _ in range(rounds):
        power = 3 ** exponent
    return power % 1000003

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
