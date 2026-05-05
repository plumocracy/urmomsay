# urmomsay

`urmomsay` is a tiny Rust command-line program inspired by `cowsay`.

It prints a speech bubble containing whatever message you pass in, followed by ASCII art of a large, stylish mom.

## Example

```bash
urmomsay lol get rekt
```

Output:

```text
 ______________
< lol get rekt >
 --------------
        \
         \
          \
      ( @ @ )  ( @ @ )
    (@  ~~~~~~  @) @@
   (@  /'''''''\ @)
   (@  | ^   ^ | @)
    (@  |  >  |  @)
    (@  | \___/ |  @)
     (@ \______/ @)
         |    |
   ~~~~~~|    |~~~~~~
  /  /   |    |   \  \
 | /  ~~~|    |~~~  \ |
 |/   (  )    (  )   \|
 |   /  ________  \   |
 |  | / |  BOW  | \ |  |
 |  |   | (  ><) |   |  |
  \  \  |________|  /  /
   \  ~~~~~~~~~~~~~~  /
   /~~~~~~~~~~~~~~~~~~~~\
  / /  ~~~~~~~~~~~~~~  \ \
 / /  /                \ \ \
/ /  /  *  *  *  *  *   \ \ \
\/  /___________________  \/
     |   |         |   |
     |   |         |   |
    _|___|_       _|___|_
   /______/       \______\
```

## Installation

Clone the repo:

```bash
git clone <your-repo-url>
cd urmomsay
```

Build it with Cargo:

```bash
cargo build --release
```

The binary will be created at:

```bash
target/release/urmomsay
```

You can run it directly:

```bash
./target/release/urmomsay hello from mom
```

Or install it locally:

```bash
cargo install --path .
```

Then run it from anywhere:

```bash
urmomsay hello from mom
```

## Usage

```bash
urmomsay <message>
```

Example:

```bash
urmomsay never talk to me or my son ever again
```

If no message is provided, the program prints:

```text
usage: urmomsay <message>
```

## Features

- Single-file Rust program
- No external dependencies
- Wraps long messages into a speech bubble
- Extremely important mom-based ASCII technology
- Works anywhere Rust works

## Development

Run the program locally with Cargo:

```bash
cargo run -- lol get rekt
```

Format the code:

```bash
cargo fmt
```

Build a release binary:

```bash
cargo build --release
```

## Project Structure

```text
urmomsay/
├── Cargo.toml
├── README.md
└── src/
    └── main.rs
```

## License

MIT

Do whatever you want with it. Make your mom proud.
