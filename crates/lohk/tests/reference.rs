//! Lohk's number types checked against an outside reference, Python, on random numbers from a fixed seed (D115,
//! D116, D124 to D127): integers against Python's `int`, `Decimal` against Python's `decimal` set to
//! decimal128's rules (34 digits, its exponents, a tie to even) and to whole numbers past them (D254), and the exact values
//! answers are worked out as against exact fractions.
//! Each case is worked out by Lohk here and by Python in a process of its own, and every line must match.

use std::fmt::Write as _;
use std::io::Write as _;
use std::process::{Command, Stdio};

use lohk::big::Big;
use lohk::decimal::{Decimal, Exact, NumberError, SmallDecimal};

/// A fixed-seed source of random numbers, so a failing case can be run again.
struct Random(u64);

impl Random {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }

    fn below(&mut self, limit: u64) -> u64 {
        self.next() % limit.max(1)
    }

    /// An integer's digits, now and then all nines or a one and zeros, where carries run furthest.
    fn digits(&mut self, count: usize) -> String {
        let shape = self.below(10);
        let mut text = String::with_capacity(count);
        for index in 0..count {
            let digit = match shape {
                0 => 9,
                1 if index == 0 => 1,
                1 => 0,
                _ => self.below(10),
            };
            text.push(char::from(b'0' + u8::try_from(digit).unwrap_or(0)));
        }
        let trimmed = text.trim_start_matches('0');
        if trimmed.is_empty() { "0".to_owned() } else { trimmed.to_owned() }
    }

    fn sign(&mut self) -> &'static str {
        if self.below(2) == 0 { "-" } else { "" }
    }
}

/// Runs a Python program, giving what it prints, or nothing when Python can't be run here.
fn python(program: &str) -> Option<String> {
    let mut child =
        Command::new("python3").arg("-I").arg("-").stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().ok()?;
    child.stdin.take()?.write_all(program.as_bytes()).ok()?;
    let output = child.wait_with_output().ok()?;
    assert!(output.status.success(), "Python stopped: {}", String::from_utf8_lossy(&output.stdout));
    Some(String::from_utf8_lossy(&output.stdout).into_owned())
}

/// Compares Lohk's lines with Python's, naming the first case that differs.
fn agree(what: &str, cases: &[String], lohk: &[String], program: &str) {
    let Some(reference) = python(program) else {
        eprintln!("{what}: Python isn't here, so nothing was compared");
        return;
    };
    let reference: Vec<&str> = reference.lines().collect();
    assert_eq!(reference.len(), lohk.len(), "{what}: Python gave {} lines for {} cases", reference.len(), lohk.len());
    for ((case, ours), theirs) in cases.iter().zip(lohk).zip(reference) {
        assert_eq!(ours, theirs, "{what}: {case}");
    }
}

fn error_name(error: NumberError) -> &'static str {
    match error {
        NumberError::ByZero => "by_zero",
        NumberError::TooBig => "too_big",
        NumberError::Negative => "negative",
    }
}

// trace: D115
#[test]
fn int_numbers_agree_with_python() {
    let mut random = Random(0x0dd_b1a5_e5ba_d5ee);
    let mut cases = Vec::new();
    let mut lohk = Vec::new();
    let mut program = String::from("import sys\nsys.set_int_max_str_digits(0)\ncases = [\n");
    for round in 0..1500 {
        // Mostly ordinary sizes, now and then thousands of digits, past the faster methods' switch-overs.
        let size = |random: &mut Random| match random.below(10) {
            0..=5 => usize::try_from(random.below(40) + 1).unwrap_or(1),
            6..=8 => usize::try_from(random.below(400) + 1).unwrap_or(1),
            _ => usize::try_from(random.below(12_000) + 1).unwrap_or(1),
        };
        let (left_size, right_size) = (size(&mut random), size(&mut random));
        let a = format!("{}{}", random.sign(), random.digits(left_size));
        let b = format!("{}{}", random.sign(), random.digits(right_size));
        let (x, y) = (Big::parse(&a).unwrap_or_default(), Big::parse(&b).unwrap_or_default());
        let operation = ["add", "subtract", "multiply", "floor", "truncate", "text", "power", "root"][round % 8];
        let line = match operation {
            "add" => x.add(&y).to_decimal(),
            "subtract" => x.subtract(&y).to_decimal(),
            "multiply" => x.multiply(&y).to_decimal(),
            "floor" | "truncate" => {
                let divided = if operation == "floor" { x.divide_floor(&y) } else { x.divide_truncating(&y) };
                match divided {
                    Some((quotient, remainder)) => format!("{} {}", quotient.to_decimal(), remainder.to_decimal()),
                    None => "by_zero".to_owned(),
                }
            }
            "text" => Big::parse(&x.to_decimal()).map_or_else(|| "unread".to_owned(), |back| back.to_decimal()),
            "power" => {
                let exponent = random.below(30);
                let written = &a[..a.len().min(30)];
                let base = Big::parse(written).unwrap_or_default();
                let _ = writeln!(program, "  ('power', '{written}', '{exponent}'),");
                cases.push(format!("{operation} {written}"));
                lohk.push(base.power(exponent).to_decimal());
                continue;
            }
            _ => x.abs().square_root_floor().to_decimal(),
        };
        let _ = writeln!(program, "  ('{operation}', '{a}', '{b}'),");
        cases.push(format!("{operation} of numbers of {left_size} and {right_size} digits"));
        lohk.push(line);
    }
    program.push_str(
        "]\nimport math\nfor op, a, b in cases:\n    a, b = int(a), int(b)\n    if op == 'add': print(a + b)\n    elif op == 'subtract': print(a - b)\n    elif op == 'multiply': print(a * b)\n    elif op in ('floor', 'truncate'):\n        if b == 0: print('by_zero'); continue\n        if op == 'floor': q, r = divmod(a, b)\n        else:\n            q = abs(a) // abs(b) * (1 if (a < 0) == (b < 0) else -1); r = a - q * b\n        print(q, r)\n    elif op == 'text': print(int(str(a)))\n    elif op == 'power': print(a ** b)\n    else: print(math.isqrt(abs(a)))\n",
    );
    agree("integers", &cases, &lohk, &program);
}

/// A random exact number: up to 34 digits, its exponent mostly near zero, now and then near either end of its range.
fn random_decimal(random: &mut Random) -> SmallDecimal {
    let size = usize::try_from(random.below(34) + 1).unwrap_or(1);
    let coefficient = random.digits(size).parse::<u128>().unwrap_or(0);
    let exponent = match random.below(10) {
        0 => -6176 + i32::try_from(random.below(40)).unwrap_or(0),
        1 => 6111 - i32::try_from(random.below(40)).unwrap_or(0),
        _ => i32::try_from(random.below(41)).unwrap_or(0) - 20,
    };
    SmallDecimal { negative: random.below(2) == 0, coefficient, exponent }
}

/// An answer, with the exponent it kept; without one, as an amount, when a number it came from had grown, since those keep
/// none (D254).
fn decimal_line(result: Result<Decimal, NumberError>, exponents: bool) -> String {
    match result {
        Ok(Decimal::Grown(value)) => format!("grown {}", value.to_decimal()),
        Ok(Decimal::Small(value)) if !exponents => {
            let amount = value.exact().trimmed(1 << 20);
            if value.is_zero() {
                "0".to_owned()
            } else {
                format!("{} {}", amount.coefficient.to_decimal(), amount.exponent)
            }
        }
        Ok(Decimal::Small(value)) if value.coefficient == 0 => format!("0 {}", value.exponent),
        Ok(Decimal::Small(value)) => {
            format!("{}{} {}", if value.negative { "-" } else { "" }, value.coefficient, value.exponent)
        }
        Err(error) => error_name(error).to_owned(),
    }
}

fn python_decimal(value: &SmallDecimal) -> String {
    format!("D('{}{}E{}')", if value.negative { "-" } else { "" }, value.coefficient, value.exponent)
}

// trace: D116, D124, D125, D127, D254
#[test]
fn decimals_agree_with_python_decimal128() {
    let mut random = Random(0x1234_fedc_ba98_7654);
    let mut cases = Vec::new();
    let mut lohk = Vec::new();
    let mut program = String::from(
        "import decimal, math, sys\nfrom fractions import Fraction as F\nfrom decimal import Decimal as D\nsys.set_int_max_str_digits(0)\nc = decimal.Context(prec=34, Emax=6144, Emin=-6143, rounding=decimal.ROUND_HALF_EVEN, clamp=1, traps=[decimal.Overflow, decimal.DivisionByZero, decimal.InvalidOperation])\ndecimal.setcontext(c)\ndef show(v, exponents):\n    s, digits, e = v.as_tuple()\n    n = int(''.join(map(str, digits)))\n    if not exponents:\n        if n == 0: return '0'\n        while n % 10 == 0: n //= 10; e += 1\n    return f\"0 {e}\" if n == 0 else f\"{'-' if s else ''}{n} {e}\"\ndef past(v): return v != 0 and v.adjusted() >= 34\ndef whole(op, a, b):\n    a, b = F(a), F(b)\n    if op == 'add': return round(a + b)\n    if op == 'subtract': return round(a - b)\n    if op == 'multiply': return round(a * b)\n    if op == 'divide': return round(a / b)\n    x = abs(a); s = math.isqrt(x.numerator // x.denominator); half = F(2 * s + 1, 2) ** 2\n    return s + 1 if x > half or (x == half and s % 2) else s\ncases = [\n",
    );
    for round in 0..3000 {
        let (a, b) = (random_decimal(&mut random), random_decimal(&mut random));
        let operation = ["add", "subtract", "multiply", "divide", "root"][round % 5];
        let (left, right) = (Decimal::from(a), Decimal::from(b));
        let answer = match operation {
            "add" => Ok(left.add(&right)),
            "subtract" => Ok(left.subtract(&right)),
            "multiply" => Ok(left.multiply(&right)),
            "divide" => left.divide(&right),
            _ => left.abs().square_root(),
        };
        let line = decimal_line(answer, !a.is_past_point() && !b.is_past_point());
        let _ = writeln!(program, "  ('{operation}', {}, {}),", python_decimal(&a), python_decimal(&b));
        cases.push(format!("{operation} {} {}", python_decimal(&a), python_decimal(&b)));
        lohk.push(line);
    }
    program.push_str(
        "]\nfor op, a, b in cases:\n    try:\n        if op == 'add': r = c.add(a, b)\n        elif op == 'subtract': r = c.subtract(a, b)\n        elif op == 'multiply': r = c.multiply(a, b)\n        elif op == 'divide': r = c.divide(a, b)\n        else: r = c.sqrt(abs(a))\n        if past(r): print('grown', whole(op, a, b))\n        else: print(show(r, not past(a) and not past(b)))\n    except decimal.Overflow: print('grown', whole(op, a, b))\n    except decimal.DivisionByZero: print('by_zero')\n    except decimal.InvalidOperation: print('by_zero' if op == 'divide' else 'invalid')\n",
    );
    agree("decimals", &cases, &lohk, &program);
}

// trace: D116, D127
#[test]
fn exact_values_agree_with_exact_fractions() {
    let mut random = Random(0x7777_1234_abcd_0001);
    let mut cases = Vec::new();
    let mut lohk = Vec::new();
    let mut program = String::from("from fractions import Fraction as F\ncases = [\n");
    let make = |random: &mut Random| {
        let size = usize::try_from(random.below(80) + 1).unwrap_or(1);
        let text = format!("{}{}", random.sign(), random.digits(size));
        let exponent = i64::try_from(random.below(61)).unwrap_or(0) - 30;
        (Exact::new(Big::parse(&text).unwrap_or_default(), exponent), format!("F({text}) * F(10) ** {exponent}"))
    };
    for round in 0..2000 {
        let ((a, a_text), (b, b_text)) = (make(&mut random), make(&mut random));
        let operation = ["add", "subtract", "multiply"][round % 3];
        let result = match operation {
            "add" => a.add(&b),
            "subtract" => a.subtract(&b),
            _ => a.multiply(&b),
        };
        // An exact value, as a fraction in lowest terms.
        let line = if result.exponent >= 0 {
            let whole = result.coefficient.multiply(&Big::from_u64(10).power(result.exponent.unsigned_abs()));
            format!("fraction {} 1", whole.to_decimal())
        } else {
            let under = Big::from_u64(10).power(result.exponent.unsigned_abs());
            format!("fraction {} {}", result.coefficient.to_decimal(), under.to_decimal())
        };
        let _ = writeln!(program, "  ('{operation}', {a_text}, {b_text}),");
        cases.push(format!("{operation} {a_text} {b_text}"));
        lohk.push(line);
    }
    program.push_str(
        "]\ndef exact(f):\n    d = f.denominator\n    for p in (2, 5):\n        while d % p == 0: d //= p\n    return d == 1\nfor op, a, b in cases:\n    if op == 'add': r = a + b\n    elif op == 'subtract': r = a - b\n    elif op == 'multiply': r = a * b\n    else:\n        if b == 0: print('by_zero'); continue\n        r = a / b\n        if not exact(r): print('inexact'); continue\n    print('fraction', r.numerator, r.denominator)\n",
    );
    // Lohk's fraction isn't in lowest terms; Python's is, so Lohk's is reduced the same way before comparing.
    let lohk: Vec<String> = lohk.into_iter().map(|line| lowest_terms(&line)).collect();
    agree("exact values", &cases, &lohk, &program);
}

/// A "fraction n d" line in lowest terms.
fn lowest_terms(line: &str) -> String {
    let mut parts = line.split(' ');
    let (Some("fraction"), Some(numerator), Some(denominator)) = (parts.next(), parts.next(), parts.next()) else {
        return line.to_owned();
    };
    let (mut numerator, mut denominator) =
        (Big::parse(numerator).unwrap_or_default(), Big::parse(denominator).unwrap_or_default());
    let (two, five) = (Big::from_u64(2), Big::from_u64(5));
    for factor in [&two, &five] {
        while !denominator.compare(&Big::from_u64(1)).is_eq() {
            let (Some((n, n_rest)), Some((d, d_rest))) =
                (numerator.divide_truncating(factor), denominator.divide_truncating(factor))
            else {
                break;
            };
            if !n_rest.is_zero() || !d_rest.is_zero() {
                break;
            }
            (numerator, denominator) = (n, d);
        }
    }
    format!("fraction {} {}", numerator.to_decimal(), denominator.to_decimal())
}

/// One random program on whole numbers of any size, in Lohk and in Python: names copied to one another, into and out of
/// a list and a record, given to a procedure and changed with maths, in loops.
fn whole_program(random: &mut Random) -> (String, String) {
    let mut lohk = String::new();
    let mut python = String::from("def run():\n");
    let in_procedure = random.below(2) == 0;
    let mut depth = usize::from(in_procedure);
    lohk.push_str(
        "record Box\n    n : Int\nend\nproc mix(one : Int, two : Int) -> Int\n    mut t <- one\n    t <- _ + two\n    t <- _ * 3\n    return t\nend\nproc sum(one : Int, two : Int) -> Int\n    mut t <- 0\n    for unused turn from 1 to 3\n        t <- _ + one\n        t <- _ + two\n        t <- _ - 7\n    end\n    return t\nend\n",
    );
    if in_procedure {
        lohk.push_str("proc run -> Text\n");
    }
    let mut line = |depth: usize, ours: &str, theirs: &str| {
        let _ = writeln!(lohk, "{}{ours}", "    ".repeat(depth));
        let _ = writeln!(python, "{}{theirs}", "    ".repeat(depth + usize::from(!in_procedure)));
    };
    for name in ["a", "b", "c"] {
        let count = 1 + usize::try_from(random.below(30)).unwrap_or(0);
        let start = Big::parse(&random.digits(count)).unwrap_or_default().to_decimal();
        line(depth, &format!("mut {name} <- {start}"), &format!("{name} = {start}"));
    }
    line(depth, "mut kept <- {a}", "kept = [a]");
    line(depth, "mut box <- Box{n: b}", "box = b");
    // Each changes at least once, as a `mut` name must.
    line(depth, "kept |> add(c)", "kept.append(c)");
    line(depth, "box'n <- _ + 1", "box = box + 1");
    for name in ["a", "b", "c"] {
        line(depth, &format!("{name} <- _ - 1"), &format!("{name} = {name} - 1"));
    }
    let mut open = 0;
    for step in 0..20 + random.below(20) {
        let mut name = || ["a", "b", "c"][usize::try_from(random.below(3)).unwrap_or(0)];
        let (x, y, z) = (name(), name(), name());
        let number = 1 + random.below(1 << 40);
        let operator = ["+", "-", "*"][usize::try_from(random.below(3)).unwrap_or(0)];
        let adding = ["+", "-"][usize::try_from(random.below(2)).unwrap_or(0)];
        match random.below(13) {
            0..=2 => line(depth, &format!("{x} <- _ {adding} {y}"), &format!("{x} = {x} {adding} {y}")),
            3 => line(depth, &format!("{x} <- _ {operator} {number}"), &format!("{x} = {x} {operator} {number}")),
            4 => line(depth, &format!("{x} <- {y}"), &format!("{x} = {y}")),
            5 => line(depth, &format!("{x} <- {y} {adding} {z}"), &format!("{x} = {y} {adding} {z}")),
            6 => line(depth, &format!("kept |> add({x})"), &format!("kept.append({x})")),
            7 => line(depth, &format!("{x} <- kept[pos: 1]"), &format!("{x} = kept[0]")),
            8 => line(depth, &format!("box'n <- _ {adding} {x}"), &format!("box = box {adding} {x}")),
            9 => line(depth, &format!("{x} <- box'n"), &format!("{x} = box")),
            10 => line(depth, &format!("{x} <- mix({y}, {z})"), &format!("{x} = ({y} + {z}) * 3")),
            11 => line(depth, &format!("{x} <- sum({y}, {z})"), &format!("{x} = ({y} + {z}) * 3 - 21")),
            _ if open < 2 => {
                line(depth, &format!("for unused round{step} from 1 to 3"), &format!("for round{step} in range(3):"));
                depth += 1;
                open += 1;
                line(depth, "a <- _ + 1", "a = a + 1");
            }
            _ => {}
        }
        // Now and then cut down, so small numbers and big ones take turns.
        if random.below(6) == 0 {
            line(depth, &format!("{x} <- _ rem.floor 10 ** 21"), &format!("{x} = {x} % 10**21"));
        }
        if random.below(9) == 0 {
            line(depth, "box'n <- _ rem.trunc 10 ** 15", "box = abs(box) % 10**15 * (1 if box > 0 else -1)");
        }
    }
    while open > 0 {
        depth -= 1;
        open -= 1;
        line(depth, "end", "pass");
    }
    line(depth, "n = box'n", "shown = '{' + ', '.join(map(str, kept)) + '}'");
    if in_procedure {
        line(depth, "return \"{a} {b} {c} {n} {kept}\"", "return f'{a} {b} {c} {box} {shown}'");
        lohk.push_str("end\nshown = run()\nshow_msg(shown)\n");
    } else {
        line(depth, "show_msg(\"{a} {b} {c} {n} {kept}\")", "return f'{a} {b} {c} {box} {shown}'");
    }
    (lohk, python)
}

/// trace: D15, D243. A copy of a big whole number never changes with the name it was copied from, however the VM keeps
/// them, and what's changed where it is comes out as what's made anew.
#[test]
fn d243_programs_on_big_whole_numbers_agree_with_python() {
    let mut random = Random(0x0243_5EED_1234_ABCD);
    let (mut cases, mut shown, mut program) = (Vec::new(), Vec::new(), String::new());
    for _ in 0..400 {
        let (ours, theirs) = whole_program(&mut random);
        let output = std::sync::Arc::new(std::sync::Mutex::new(String::new()));
        let into = std::sync::Arc::clone(&output);
        let mut doors = lohk::Doors::new();
        let opened = doors.add("show_msg", move |text: String| {
            if let Ok(mut into) = into.lock() {
                *into = text;
            }
        });
        assert!(opened.is_ok());
        let limits = lohk::Limits { steps: 10_000_000, memory: 1 << 20 };
        if let Err(why) = lohk::Script::load("whole.lohk", &ours, &doors, limits) {
            panic!("{why}\n{ours}");
        }
        shown.push(output.lock().map(|text| text.clone()).unwrap_or_default());
        program.push_str(&theirs);
        program.push_str("print(run())\n");
        cases.push(ours);
    }
    agree("programs on whole numbers", &cases, &shown, &program);
}
