# mini-partt-parser

A tiny Pratt parser example in Rust that parses expressions into S-expressions.

The implementation idea is based on [Simple but Powerful Pratt Parsing](https://matklad.github.io/2020/04/13/simple-but-powerful-pratt-parsing.html).

## Supported Syntax

- Atoms: digits and letters
- Prefix operators: `+`, `-`
- Postfix operators: `!`, `[]`
- Infix operators: `=`, `? :`, `+`, `-`, `*`, `/`, `.`
- Grouping with parentheses: `(...)`

## Usage

```bash
cargo run
```

Enter one expression per line. The program prints the corresponding S-expression:

```text
1 + 2 * 3
(+ 1 (* 2 3))
```

You can also pipe input directly:

```bash
printf 'a + b * c\n' | cargo run -q
```

Output:

```text
(+ a (* b c))
```

## How It Works

`expr_bp` uses the minimum binding power `min_bp` to control recursion:

1. Parse the left-hand side `lhs`, including atoms, parentheses, and prefix operators.
2. Repeatedly inspect the next operator and its binding power.
3. If the operator binding power is lower than `min_bp`, the current expression ends.
4. Otherwise, consume the operator, recursively parse the right-hand side, and build a new `lhs`.

By assigning left and right binding powers to operators, precedence and associativity fall out naturally.
