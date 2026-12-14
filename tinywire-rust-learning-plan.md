# Rust Learning Plan: Binary Encoder/Decoder

As of 2026-12-14

## How to use this plan

The goal is to understand DDIA's encoding and evolution chapter by building it. Rust is the tool, not the subject, so this plan makes the design decisions for you and tells you exactly which Rust features to use at each step.

- **Follow the steps in order.** Each milestone gives you the design, the steps, and a cheat sheet of the exact Rust methods you need. You shouldn't have to search for anything.
- **Don't redesign.** The format, the function shapes and the scope are already decided. If you have a better idea, write it in a "Later" list and keep going.
- **Only open the "If stuck" links when you're actually stuck.** They're a fallback, not required reading.
- **Ask Claude only about bugs or concepts.** Paste the error, say which step you're on, and say what you expected.
- **Finish each milestone with passing tests and a git tag** (`m1-done`, `m2-done` and so on).
- **Pair it with the book.** Each milestone names the DDIA concept it teaches. Read that section of the chapter before you start the milestone.

Rough pace: 3 to 6 days per milestone part-time, so about 4 to 6 weeks in total. Most of the slow Rust parts from the old plan are cut (see the last section).

## The project: tinywire

tinywire is a mini Protobuf. It's a Rust library that turns structs into compact bytes and back, plus a small command-line tool to look at those bytes.

**At the end it can:**

- Encode and decode bools, unsigned and signed integers (as varints), f64, strings, raw bytes, nested structs and lists
- Use Protobuf's tag-length-value wire format, so every field carries its field number and type
- Let version 1 and version 2 of a struct read each other's data (backward and forward compatibility)
- Return typed errors on bad input instead of panicking
- `dump` any file as hex (your M1 viewer), `inspect` tinywire bytes field by field, and `compare` its size and speed against JSON

**Project layout (decided for you).** Everything lives in one cargo package called `tinywire`, which holds both a library and a binary:

| File | What goes in it | Milestone |
| --- | --- | --- |
| `src/main.rs` | The command-line tool: reads the arguments and calls the library | M1, M7 |
| `src/lib.rs` | Declares the library's modules with `pub mod` | M2 |
| `src/error.rs` | Your `DecodeError` enum | M2 onwards |
| `src/primitives.rs` | Numbers, varints, strings and bytes | M2 to M4 |
| `src/message.rs` | Field keys, the `Encode` and `Decode` traits, skipping fields | M5, M6 |
| `tests/compat.rs` | Version 1 vs version 2 compatibility tests | M6 |

Create it with `cargo new tinywire`, then add `src/lib.rs` when you reach M2. Cargo automatically treats `main.rs` as the binary and `lib.rs` as the library, and inside `main.rs` you refer to library items as `tinywire::primitives::...`. Run the tool with `cargo run -- dump somefile.txt`: everything after `--` is passed to your program as arguments.

## Milestones at a glance

There are 7 milestones, and each one proves one idea from DDIA's encoding chapter.

- [ ] **M1 · Byte viewer:** see exactly what bytes are. *DDIA: encoding means turning data into a byte sequence.*
- [ ] **M2 · Fixed-width numbers:** numbers to bytes and back. *DDIA: binary encodings vs text formats like JSON.*
- [ ] **M3 · Varints and ZigZag:** compact integers. *DDIA: how Protobuf and Thrift's compact protocol save space.*
- [ ] **M4 · Strings and bytes:** length-prefixed data. *DDIA: length-delimited fields, and why JSON can't hold raw binary.*
- [ ] **M5 · Messages:** the real format, with field tags. *DDIA: field tags in Protobuf and Thrift.*
- [ ] **M6 · Schema evolution:** v1 and v2 read each other's data. *DDIA: backward and forward compatibility.*
- [ ] **M7 · Inspect and compare:** your format vs JSON. *DDIA: the size and speed argument for binary formats.*

## M1 · Byte viewer

**DDIA idea:** encoding turns data into a sequence of bytes. Before you can encode anything, you need a way to see bytes. You'll use this viewer in every later milestone.

**What you build:** `cargo run -- dump <file>` prints the file the way `xxd` does:

```
00000000: 4865 6c6c 6f2c 2077 6f72 6c64 210a       Hello, world!.
```

The offset comes first (8 hex digits), then 16 bytes as hex in pairs, then the same bytes as text, with `.` for anything unprintable.

**Steps:**

1. **Get the file path.** `std::env::args()` returns an iterator over the arguments. Collect it once into a `Vec<String>` with `.collect()`, then use `args.get(1)` for the command (`dump`) and `args.get(2)` for the path. Both return an `Option<&String>`, and index 0 is the program name. If either is missing, print a usage line with `eprintln!` and stop with `std::process::exit(1)`.
2. **Read the file.** `std::fs::read(&path)` returns `Result<Vec<u8>, std::io::Error>`. Use `match`: on `Err(e)`, print `error: {e}` with `eprintln!` and exit with code 1.
3. **Split into rows.** `for (i, row) in bytes.chunks(16).enumerate()`. Each `row` is a `&[u8]` holding up to 16 bytes (the last one can be shorter), and `i` is the row number.
4. **Build the offset.** `format!("{:08x}", i * 16)`.
5. **Build the hex part as a `String`.** Loop `for pair in row.chunks(2)`, and for each byte in the pair, `push_str(&format!("{:02x}", b))`. After each pair, push a space.
6. **Build the ASCII part as a `String`.** For each byte in the row: if `b.is_ascii_graphic() || b == b' '`, push `b as char`, otherwise push `'.'`.
7. **Print the line** with the hex part padded to a fixed width so the text column lines up on the short last row: `println!("{}: {:<40} {}", offset, hex, ascii)`. `{:<40}` left-aligns and pads with spaces to 40 characters. Compare with `xxd` and adjust the width by one if the columns are off.

**Rust cheat notes (the things that tripped you up):**

- A `Vec<u8>` is a growable array on the heap. A `&[u8]` slice is a borrowed view into it: a pointer and a length, with no copy.
- `chunks(n)` is called **once** and returns an iterator of slices. It never changes the original vector. It's a method on the slice or vector itself, not on `.iter()`.
- Looping over a `&[u8]` gives you `&u8` references. Write `for &b in pair` to get plain `u8` values, or use `*b`. That's what fixes `From<&u8> is not implemented for char`.
- Arrays, vectors and slices can't be printed with `{}`. For quick debugging use `{:?}`, or `{:02x?}` for hex.
- Slicing past the end (`&row[0..20]` on a 16-byte row) panics. `.get(0..20)` returns `None` instead.
- `String::push(char)` adds one character and `push_str(&str)` adds text. The `String` must be declared with `mut`.

**Done when:**

- [ ] The output matches `xxd` on a `.txt` file and a `.png` file
- [ ] An empty file prints nothing and doesn't crash
- [ ] A missing file prints a friendly error, and running with no arguments prints the usage line
- [ ] Committed and tagged `m1-done`

**If stuck:** [Book 4.3 Slices](https://doc.rust-lang.org/book/ch04-03-slices.html), [12.1 Command Line Arguments](https://doc.rust-lang.org/book/ch12-01-accepting-command-line-arguments.html), [std::fmt](https://doc.rust-lang.org/std/fmt/index.html), [slice methods](https://doc.rust-lang.org/std/primitive.slice.html)

## M2 · Fixed-width numbers

**DDIA idea:** binary formats store numbers as raw bytes instead of text. The number 1337 is 4 characters in JSON, and JSON can't even tell integers from floats. As an `i64` it's always exactly 8 bytes, which is precise but wasteful for small numbers. M3 fixes that.

**What you build:** functions that append `bool`, `u32`, `u64`, `i64` and `f64` to a byte buffer in little-endian order, and read them back.

**Design (decided for you):**

- **Writing:** every write function takes the buffer and a value and appends to the buffer, for example `write_u64(buf: &mut Vec<u8>, v: u64)`.
- **Reading:** every read function takes the input and a position, moves the position forward, and returns a `Result`, for example `read_u64(buf: &[u8], pos: &mut usize) -> Result<u64, DecodeError>`.
- **Errors:** in `src/error.rs`, a `pub enum DecodeError` with `UnexpectedEnd` and `InvalidBool(u8)` for now. Put `#[derive(Debug, PartialEq)]` above it so tests can compare errors.
- **Bools:** one byte, `1` for true and `0` for false. Any other byte is `InvalidBool(that_byte)`.

**Steps:**

1. Create `src/lib.rs` containing `pub mod error;` and `pub mod primitives;`, then create both files. In `primitives.rs`, add `use crate::error::DecodeError;` at the top.
2. **Write functions.** `v.to_le_bytes()` turns any number type into a byte array (`[u8; 8]` for u64, i64 and f64, `[u8; 4]` for u32). Append it with `buf.extend_from_slice(&bytes)`.
3. **A `take` helper,** used by every read function. It returns the next `n` bytes and advances `pos`, or fails with `UnexpectedEnd`. Get the bytes with `buf.get(*pos..*pos + n).ok_or(DecodeError::UnexpectedEnd)?`, then do `*pos += n`. Its signature needs a lifetime, `fn take<'a>(buf: &'a [u8], pos: &mut usize, n: usize) -> Result<&'a [u8], DecodeError>`, which tells the compiler the returned slice borrows from `buf`, not from `pos`.
4. **Read functions.** Call `take`, convert the slice to a fixed array with `let arr: [u8; 8] = slice.try_into().unwrap();` (safe, because `take` already checked the length), then `u64::from_le_bytes(arr)`. The same pattern works for every type.
5. **Tests** at the bottom of `primitives.rs`: a `#[cfg(test)] mod tests` containing `use super::*;` and functions marked `#[test]`. Each test writes a value, reads it back from position 0, and checks two things with `assert_eq!`: the value came back as `Ok(value)`, and `pos` equals `buf.len()`.
6. **Look at the bytes.** In a test, write the buffer to a file with `std::fs::write("out.bin", &buf).unwrap()`, then run `cargo run -- dump out.bin`.

**Rust cheat notes:**

- `&mut Vec<u8>` means "I'm allowed to change this vector". `&[u8]` means "I can only read it".
- `*pos += n` changes the caller's position through the `&mut usize` reference. The `*` dereferences it.
- `.ok_or(err)` turns an `Option` into a `Result`, and the `?` after it returns the error early if it's `None`.
- Little-endian means the least significant byte comes first, so `1u32` is stored as `01 00 00 00`.

**Done when:**

- [ ] Round-trip tests pass for each type, using 0, `u64::MAX`, `i64::MIN`, -1 and 1.5
- [ ] Reading from a buffer that's too short returns `Err(DecodeError::UnexpectedEnd)` instead of panicking
- [ ] Your viewer shows `1u32` as `01 00 00 00` and you can explain why
- [ ] Tagged `m2-done`

**If stuck:** [Book ch. 7 Modules](https://doc.rust-lang.org/book/ch07-00-managing-growing-projects-with-packages-crates-and-modules.html), [9.2 Result and ?](https://doc.rust-lang.org/book/ch09-02-recoverable-errors-with-result.html), [ch. 11 Testing](https://doc.rust-lang.org/book/ch11-01-writing-tests.html), [u64 docs](https://doc.rust-lang.org/std/primitive.u64.html)

## M3 · Varints and ZigZag

**DDIA idea:** Protobuf and Thrift's compact protocol use variable-length integers, so small numbers take 1 byte instead of 8. This is a big part of why their encodings are so much smaller than JSON.

**What you build:** in `primitives.rs`, `write_varint` and `read_varint` for `u64`, and `write_sint` and `read_sint` for `i64` using ZigZag. Add `VarintTooLong` to `DecodeError`.

**How varints work.** Each byte carries 7 bits of the number. The top bit (`0x80`) is a "more bytes follow" flag. The lowest 7 bits of the number go first.

*Encoding,* repeating until done:

1. Take the low 7 bits: `v & 0x7F`.
2. Shift the number down: `v >>= 7`.
3. If `v` is still not zero, push the 7 bits with the flag set (`| 0x80`) and repeat. Otherwise push them without the flag and stop.

*Decoding:* start with `result = 0` and `shift = 0`, then loop:

1. Read one byte with your `take` helper (it handles running out of input).
2. Add its 7 bits into place: `result |= ((byte & 0x7F) as u64) << shift`.
3. If the flag bit is not set (`byte & 0x80 == 0`), return `result`.
4. Otherwise `shift += 7`. If `shift` reaches 64, return `VarintTooLong`. A u64 needs at most 10 bytes, so anything longer is corrupt.

**How ZigZag works.** Negative numbers in two's complement have their top bits set, so -1 as a varint would take 10 bytes. ZigZag maps signed numbers to unsigned ones so small negatives stay small: 0 → 0, -1 → 1, 1 → 2, -2 → 3, 2 → 4. The formulas (from the Protobuf docs):

- Encode: `((n << 1) ^ (n >> 63)) as u64`, then write it as a varint.
- Decode: read a varint `u`, then `((u >> 1) as i64) ^ -((u & 1) as i64)`.

**Rust cheat notes:**

- `&` is bitwise AND, `|` is OR, `^` is XOR, and `<<` / `>>` shift bits.
- `>>` on an `i64` copies the sign bit in from the left (so `n >> 63` is all 1s for negatives and all 0s otherwise). On a `u64` it fills with 0s. ZigZag relies on this.
- `as` between `i64` and `u64` keeps the same bits and just reinterprets them.
- Shifting by 64 or more panics in debug builds. That's another reason for the `shift >= 64` check.
- Byte values in hex: write `0x7F`, `0x80`. In a test, a byte array looks like `[0xAC, 0x02]`, and you can compare `buf` against `vec![0xAC, 0x02]`.

**Done when:**

- [ ] `1` encodes to `[0x01]`, `300` to `[0xAC, 0x02]`, and `u64::MAX` to 10 bytes
- [ ] ZigZag maps 0, -1, 1, -2 to 0, 1, 2, 3
- [ ] A loop test round-trips 0 to 1000, plus every power of two and every power of two minus 1, for both varint and sint
- [ ] `[0x80]` (flag set, then nothing) returns `UnexpectedEnd`, and 11 bytes of `0xFF` return `VarintTooLong`
- [ ] Tagged `m3-done`

**If stuck:** [Protobuf encoding guide](https://protobuf.dev/programming-guides/encoding/) (the varint and signed integer sections walk through 300 byte by byte), [Rust operator expressions](https://doc.rust-lang.org/reference/expressions/operator-expr.html)

## M4 · Strings and bytes

**DDIA idea:** JSON and XML can't hold raw binary data, so people Base64-encode it, which makes it about 33% bigger. Binary formats just write a length and then the raw bytes. That same length-prefix trick is how nested messages will work in M5.

**What you build:** `write_bytes` and `read_bytes` (for `&[u8]` and `Vec<u8>`), plus `write_str` and `read_string`. Add `InvalidUtf8` to `DecodeError`.

**Format:** a varint with the number of **bytes**, then the bytes themselves.

**Steps:**

1. **`write_bytes(buf, data: &[u8])`:** `write_varint(buf, data.len() as u64)`, then `buf.extend_from_slice(data)`.
2. **`write_str(buf, s: &str)`:** just call `write_bytes(buf, s.as_bytes())`. A string is UTF-8 bytes underneath.
3. **`read_bytes(buf, pos) -> Result<Vec<u8>, DecodeError>`:** read the length with `read_varint`, convert it with `as usize`, get that many bytes with your `take` helper, and return them with `.to_vec()`, which makes an owned copy.
4. **`read_string(buf, pos) -> Result<String, DecodeError>`:** call `read_bytes`, then `String::from_utf8(bytes)`. That returns a `Result` with its own error type, so convert it with `.map_err(|_| DecodeError::InvalidUtf8)?`.
5. **Harden `take`.** A corrupt length like 2^60 would make `*pos + n` overflow and panic. Use `pos.checked_add(n).ok_or(DecodeError::UnexpectedEnd)?` to compute the end index safely.

**Rust cheat notes:**

- `s.len()` counts **bytes**, not characters. `"é".len()` is 2. That's exactly what you want here.
- `String` is owned and growable. `&str` is a borrowed view of string data. Take `&str` as input, return `String` as output.
- `|_| DecodeError::InvalidUtf8` is a tiny closure (an inline function) that ignores its argument and returns your error.
- `.to_vec()` copies a slice into a new `Vec`. Copying is fine here; the zero-copy version is an optional stretch goal.

**Done when:**

- [ ] An empty string, `"hello"`, and non-ASCII text like `"café 😀"` all round-trip
- [ ] Raw bytes, including `0x00` and `0xFF`, round-trip
- [ ] The bytes `[0xFF, 0xFE]` with a length of 2 in front return `InvalidUtf8`
- [ ] A length bigger than the remaining input returns `UnexpectedEnd`
- [ ] Tagged `m4-done`

**If stuck:** [Book 8.2 Strings](https://doc.rust-lang.org/book/ch08-02-strings.html), [String::from_utf8](https://doc.rust-lang.org/std/string/struct.String.html#method.from_utf8), [Book 13.1 Closures](https://doc.rust-lang.org/book/ch13-01-closures.html)

## M5 · Messages

**DDIA idea:** in Protobuf and Thrift, every field in the bytes is labelled with a **field tag** (a number) instead of its name. That keeps the data small, and it's the thing that makes schema evolution possible in M6.

**The wire format (same as Protobuf):**

- A message is a sequence of fields. Each field is a **key**, followed by a **value**.
- **Key** = a varint of `(field_number << 3) | wire_type`. Field numbers start at 1.
- **Wire types:**

| Wire type | Number | Used for | Value is written as |
| --- | --- | --- | --- |
| Varint | 0 | `bool`, `u64`, `i64` (ZigZag) | a varint |
| Fixed64 | 1 | `f64` | 8 bytes, little-endian |
| Length-delimited | 2 | `String`, bytes, nested messages | a varint length, then the bytes |

- **Nested message:** encode the inner struct into its own `Vec<u8>`, then write that as length-delimited bytes.
- **List (repeated field):** write the same key and value once per element. The decoder pushes each one onto a `Vec`.

**Example structs (use these):**

| Struct | Field | Number | Type |
| --- | --- | --- | --- |
| `Address` | `street` | 1 | `String` |
| `Address` | `postcode` | 2 | `u64` |
| `Person` | `id` | 1 | `u64` |
| `Person` | `name` | 2 | `String` |
| `Person` | `emails` | 3 | `Vec<String>` (repeated) |
| `Person` | `address` | 4 | `Address` (nested) |
| `Person` | `rating` | 5 | `f64` |

**Steps:**

1. In `src/message.rs` (add `pub mod message;` to `lib.rs`), define 3 constants for the wire types: `pub const WIRE_VARINT: u8 = 0;` and so on.
2. **`write_key(buf, field: u64, wire: u8)`:** writes the varint of `(field << 3) | wire as u64`. **`read_key(buf, pos)`:** reads a varint and returns `Ok((field, wire))` as a tuple, where `field = key >> 3` and `wire = (key & 7) as u8`.
3. **Two traits:** `pub trait Encode { fn encode(&self, buf: &mut Vec<u8>); }` and `pub trait Decode: Sized { fn decode(buf: &[u8]) -> Result<Self, DecodeError>; }`. `Sized` is needed because `decode` returns `Self` by value.
4. **The structs.** Put `#[derive(Debug, PartialEq, Default, Clone)]` above both. `Default` gives every field an empty or zero value, which the decoder starts from.
5. **`impl Encode for Person`:** for each field, `write_key` with its number and wire type, then the value. Loop over `emails` and write each one with key 3. For `address`, make a new `Vec`, call `self.address.encode(&mut inner)`, then `write_bytes(buf, &inner)`.
6. **`impl Decode for Person`:** start with `let mut p = Person::default();` and `let mut pos = 0;`. Then `while pos < buf.len()`, read a key and `match` on the field number: `1 => p.id = read_varint(...)?`, `3 => p.emails.push(read_string(...)?)`, `4 =>` read the bytes and call `Address::decode(&bytes)?`, and so on. For any other field number, return a new error, `UnknownField(u64)`. (M6 replaces this with skipping.) Return `Ok(p)` at the end.
7. Do the same for `Address`.

**Rust cheat notes:**

- A trait is an interface. `impl Encode for Person` is where you write Person's version of it.
- `Person::default()` works because of `#[derive(Default)]`: numbers become 0, strings and vectors become empty.
- `match` arms can run a block: `4 => { ... }`. The `_ =>` arm catches everything else.
- Returning a tuple: `Ok((field, wire))`. Unpacking it: `let (field, wire) = read_key(buf, &mut pos)?;`.
- Keys you'll see in your viewer: field 1 varint is `08`, field 2 length-delimited is `12`, field 3 is `1a`, field 4 is `22`, field 5 fixed64 is `29`.

**Done when:**

- [ ] A `Person` with 2 emails and an address round-trips with `assert_eq!`
- [ ] Bytes with the fields in a different order (build them by hand in a test, writing `name` before `id`) still decode to the same `Person`
- [ ] You've dumped an encoded `Person` with your viewer and can label every key, length and value by hand
- [ ] Tagged `m5-done`

**If stuck:** [Protobuf encoding guide](https://protobuf.dev/programming-guides/encoding/) (message structure, length-delimited records, repeated fields), [Book 10.2 Traits](https://doc.rust-lang.org/book/ch10-02-traits.html), [Book ch. 6 match](https://doc.rust-lang.org/book/ch06-02-match.html)

## M6 · Schema evolution

**DDIA idea:** this is the heart of the chapter. **Backward compatibility** means new code can read old data, and **forward compatibility** means old code can read new data. Field tags make both work: unknown tags get skipped, and missing tags get defaults.

**What you build:** a `PersonV2` next to your `Person` (which now counts as v1), a `skip_field` function, and a `tests/compat.rs` file that proves both directions work.

**PersonV2 (decided for you):** the same as `Person`, except it **drops** `emails` (field 3) and **adds** `phone: String` as field **6**. Field 3 is retired for good. Never reuse an old field number for something new.

**Steps:**

1. **`skip_field(buf, pos, wire)`** in `message.rs`, which moves `pos` past a value without using it:
    - wire type 0: `read_varint` and ignore the result
    - wire type 1: `take` 8 bytes
    - wire type 2: read the length varint, then `take` that many bytes
    - anything else: return a new error, `InvalidWireType(u8)`
2. In both decoders, replace the `UnknownField` error in the `_ =>` arm with `skip_field(buf, &mut pos, wire)?`. That one line gives you forward compatibility.
3. **Backward compatibility is already free:** fields that never appear keep their `Default` value. Notice that you didn't have to write anything for it.
4. Write `PersonV2` with its own `Encode` and `Decode` (copy Person's and change fields 3 and 6).
5. Create `tests/compat.rs`. Files in `tests/` are separate programs that use your library like any other user would, so start with `use tinywire::message::*;` (the structs and traits must be `pub`).

**The 5 tests to write:**

| Test | Encode with | Decode with | Expect |
| --- | --- | --- | --- |
| Same version | v1 | v1 | everything round-trips |
| Same version | v2 | v2 | everything round-trips |
| Backward | v1 | v2 | `id`, `name`, `address` and `rating` match, `phone` is `""`, and field 3 was skipped |
| Forward | v2 | v1 | `id`, `name`, `address` and `rating` match, `emails` is empty, and field 6 was skipped |
| Data-loss trap | v2, then decode as v1, then re-encode with v1, then decode as v2 | | `phone` is gone (`""`) |

The last test proves the trap DDIA warns about: old code that reads and rewrites a record silently drops fields it doesn't understand. The test should **pass**, documenting the loss. Fixing it (keeping unknown fields' raw bytes in a `Vec<u8>` and writing them back out) is an optional extra.

**Rust cheat notes:**

- Integration tests in `tests/` only see items marked `pub`, through the crate name `tinywire::`.
- `cargo test` runs both your unit tests and the integration tests. `cargo test --test compat` runs only that file.
- A `match` arm can bind the unmatched value: `other => return Err(DecodeError::InvalidWireType(other))`.

**Done when:**

- [ ] All 5 compatibility tests pass
- [ ] You've written a short ADR (in `docs/adr-001-evolution.md`): which changes are safe (adding fields, removing optional ones), which break (reusing a number, changing a field's type), and the data-loss trap
- [ ] Tagged `m6-done`

**If stuck:** DDIA's section on Thrift and Protocol Buffers field tags and schema evolution, [Protobuf: updating a message type](https://protobuf.dev/programming-guides/proto3/#updating), [Book 11.3 Test Organization](https://doc.rust-lang.org/book/ch11-03-test-organization.html)

## M7 · Inspect and compare (finish line)

**DDIA idea:** the chapter's size comparison. DDIA's example record is 81 bytes as JSON and 33 as Protobuf. You'll measure the same kind of gap with your own format, and also see why tags let a tool read data without knowing its schema.

**What you build:** two new commands in `main.rs`, next to `dump`:

- `cargo run --release -- compare`: builds a sample `Person`, encodes it with tinywire and with JSON, prints both sizes and timings, and writes `sample.bin` and `sample.json` to disk.
- `cargo run -- inspect sample.bin`: walks any tinywire bytes and prints one line per field, with no schema needed.

**Steps:**

1. **Command routing.** In `main.rs`, `match args.get(1).map(|s| s.as_str())` with arms `Some("dump")`, `Some("inspect")`, `Some("compare")`, and `_ =>` for the usage message. `.map(|s| s.as_str())` turns `Option<&String>` into `Option<&str>`, so you can match on string literals.
2. **Add JSON support.** In `Cargo.toml` under `[dependencies]`, add `serde = { version = "1", features = ["derive"] }` and `serde_json = "1"`. Then add `serde::Serialize, serde::Deserialize` to the derive list on `Person` and `Address`.
3. **`compare`.** Build a `Person` with realistic values (a name, 2 emails, an address, a rating). Encode it both ways: your `encode` for tinywire, and `serde_json::to_vec(&person).unwrap()` for JSON. Print both `.len()` values. Save both files with `std::fs::write`.
4. **Timing.** `let start = std::time::Instant::now();`, then encode 100,000 times in a loop, then `start.elapsed()`, which prints nicely with `{:?}`. Do the same for decoding (`Person::decode` vs `serde_json::from_slice::<Person>`). Always run this with `--release`, because debug builds are many times slower and not representative.
5. **`inspect`.** Read the file, then loop `while pos < bytes.len()`: read a key, then print based on the wire type:
    - 0: `field 1  varint  42`
    - 1: `field 5  fixed64  4.5` (read it as an f64)
    - 2: `field 2  len=5  "Alice"`. Try `String::from_utf8`. If that fails, print the bytes as hex.

    Notice what inspect can't know: whether a varint was a bool, a u64 or a ZigZag i64, or whether length-delimited bytes were a string or a nested message. That's exactly DDIA's point that the schema carries the meaning, and the tags only carry the structure.

**Done when:**

- [ ] `compare` prints sizes and encode and decode timings for both formats
- [ ] `inspect sample.bin` lists every field of the sample `Person`
- [ ] The README has a results table (bytes, encode time, decode time, for tinywire vs JSON) and a short paragraph explaining the difference in your own words
- [ ] Tagged `v1.0`. **The project is done.**

**If stuck:** [serde.rs derive guide](https://serde.rs/derive.html), [serde_json docs](https://docs.rs/serde_json), [Instant](https://doc.rust-lang.org/std/time/struct.Instant.html), [Book 14.1 Release profiles](https://doc.rust-lang.org/book/ch14-01-release-profiles.html)

## What's cut, and where to look when stuck

To keep the focus on DDIA, this version drops the Rust-heavy parts of the old plan. Skip these unless you get curious:

- **The Writer and Reader refactor.** Plain functions with a `pos` argument do the same job without fighting lifetimes.
- **Property-testing crates (proptest).** Loop tests over chosen values are enough.
- **clap and criterion.** Matching on `args` and timing with `Instant` cover it.
- **Lifetimes in depth, macros, and the `Read`/`Write` traits.** You only need the one lifetime in `take`.

**Optional extras after v1.0** (one at a time): keep unknown fields so the data-loss trap goes away, a `#[derive(Encode)]` macro, or sending tinywire messages over TCP between two programs, which leads straight into DDIA's replication chapters.

**References, only when stuck:**

- [The Rust Book](https://doc.rust-lang.org/book/): the chapters linked in each milestone
- [Rust standard library docs](https://doc.rust-lang.org/std/): search any type or method name
- [Rust by Example](https://doc.rust-lang.org/rust-by-example/): short runnable examples when the Book's explanation doesn't click
- [Protobuf encoding guide](https://protobuf.dev/programming-guides/encoding/): the real format tinywire copies
- DDIA, encoding and evolution chapter: read the matching section before each milestone
