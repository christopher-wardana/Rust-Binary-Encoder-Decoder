# Rust Learning Plan: Binary Encoder/Decoder

### How to use this plan

You finish one small milestone at a time, and every milestone ends with passing tests and a git tag. That tag is your proof it's done.

One milestone at a time. Don't start the next one until every box in "Done when" is ticked.
Read only what's listed. Each milestone links the exact chapters you need. Read those, then build. Don't read the whole Rust Book up front.
Build, then test. Write tests as you go. A milestone without tests isn't done.
Tag it. When it's done, commit and tag it (m1-done, m2-done …). Seeing the tags pile up is the point.
Stuck for 30 to 45 minutes? Ask Claude. Say what you tried, the exact error, and what you expected. You'll get concepts, which docs to look at, and what's wrong, not code.
No scope creep. A new idea goes in a "Later" list at the bottom of your README, not into the current milestone. Adding features mid-way is what usually kills projects.

Rough pace: 1 to 2 weeks per milestone part-time, so about 2 to 3 months in total. Going slower is fine. Skipping "Done when" items isn't.

## The final project: tinywire

tinywire is a mini Protobuf: a Rust library that turns your structs into compact bytes and back, plus a command-line tool to encode, decode and inspect those bytes. It's the hands-on version of DDIA's encoding and evolution chapter.

The library can:

Encode and decode bools, unsigned and signed integers (as varints), f64, strings, raw bytes, lists and nested structs
Use a tag-length-value wire format, so every field carries its field number and type
Handle schema evolution: version 1 and version 2 of a struct can read each other's data (unknown fields get skipped, missing fields get defaults)
Never panic on bad input. It returns typed errors instead (truncated data, invalid UTF-8, unknown wire type, varint too long)
Work through an Encode and Decode trait that you implement by hand for your own structs

The CLI can:

encode: convert JSON to tinywire bytes for an example message type
decode: convert tinywire bytes back to JSON
inspect: print an annotated hex dump of any tinywire bytes, showing each field's number, type, length and value

It ships with: unit tests, property-based round-trip tests, version compatibility tests, and a benchmark against JSON (size and speed), with the results written up in the README.

Deliberately left out: schema files, code generation, derive macros and networking. These are stretch goals once the core is done.

## Milestones at a glance

There are 9 milestones, and each one is a small finished thing that the next one builds on.

[ ] M0 · Setup and warm-up: Rust installed, project created, Rustlings basics done
[ ] M1 · Byte viewer: a hex dump tool you'll use to look at your own output
[ ] M2 · Fixed-width numbers: encode and decode bools, integers and floats
[ ] M3 · Varints and ZigZag: compact variable-length integers
[ ] M4 · Strings and bytes: length-prefixed text and binary data
[ ] M5 · Writer and Reader: refactor everything into two clean types
[ ] M6 · Messages: the real tag-length-value format, with nested structs and lists
[ ] M7 · Schema evolution: v1 and v2 read each other's data
[ ] M8 · CLI and benchmarks: encode, decode and inspect commands, plus a comparison against JSON (finish line)
Milestones in detail

Each milestone lists what to build, the concepts it teaches, where to learn them, and a checklist that tells you when you're done.

### M0 · Setup and warm-up

Build: Install Rust with rustup, create a tinywire library crate with cargo, and work through the first part of Rustlings.

Concepts: cargo (new, build, run, test), variables and mutability, functions, control flow, ownership and borrowing basics.

Learn from:

The Rust Book, ch. 1–4 (Getting Started up to Understanding Ownership)
Rustlings, up to and including the move semantics exercises

Done when:

[ ] cargo test runs on your empty tinywire crate
[ ] Rustlings is done through move semantics
[ ] You can explain in your own words why you can't use a value after it has been moved

### M1 · Byte viewer

Build: A small command-line tool that reads any file and prints the offset, 16 bytes per line in hex, and the ASCII text alongside, like xxd. You'll reuse it to look at your own encoded output later.

Concepts: Vec<u8> and byte slices, reading files, Result and the ? operator, iterating in chunks, hex formatting, command-line arguments.

Learn from:

Book 4.3 Slices, 8.1 Vectors, ch. 9 Error Handling, 12.1 Command Line Arguments
std docs: fs::read, slice chunks, std::fmt (the hex formatting part)

Done when:

[ ] The output matches xxd on 3 different files
[ ] A bad file path prints a friendly error instead of panicking

### M2 · Fixed-width numbers

Build: A library module that encodes bools, u32, u64, i64 and f64 into a byte buffer in little-endian order, and decodes them back.

Concepts: endianness, converting numbers to and from bytes, modules and pub, your own error enum (such as "unexpected end of input"), match, unit tests, and why a decoder must always check how many bytes are left.

Learn from:

Book ch. 6 Enums, ch. 7 Modules, 9.2 Result, ch. 11 Testing
std docs: u64 (look at to_le_bytes and from_le_bytes)
Endianness on Wikipedia

Done when:

[ ] Round-trip tests pass for each type, including 0, the maximum, the minimum and negative values
[ ] Decoding a truncated buffer returns your error instead of panicking
[ ] You've looked at the encoded bytes with your M1 viewer and can read them by hand

### M3 · Varints and ZigZag

Build: Variable-length integers (base-128 varints) so small numbers take fewer bytes, plus ZigZag encoding so small negative numbers stay small too. These replace your fixed-width integers.

Concepts: bitwise operators (&, |, <<, >>), loops, integer overflow and checked arithmetic, the ZigZag mapping, property-based testing (testing with thousands of random inputs).

Learn from:

Protobuf encoding guide: the base-128 varints and signed integers sections
Rust Reference: operator expressions
proptest docs for property tests

Done when:

[ ] 1 encodes to 1 byte and 300 encodes to 2 bytes, matching the Protobuf guide's example
[ ] A property test round-trips random u64 and i64 values
[ ] A malformed varint (more than 10 bytes) returns an error

### M4 · Strings and bytes

Build: Length-prefixed strings and byte arrays: a varint length, then the data.

Concepts: String vs &str, UTF-8, handling invalid UTF-8, bounds checks when slicing. Optionally, lifetimes, so decoded strings can borrow from the input instead of copying it.

Learn from:

Book 8.2 Strings, 4.3 Slices, 10.3 Lifetimes (optional)
std docs: String::from_utf8

Done when:

[ ] Empty strings and non-ASCII text (emoji, accents) round-trip correctly
[ ] Invalid UTF-8 returns an error
[ ] A length prefix bigger than the remaining input returns an error

### M5 · Writer and Reader

Build: A refactor. Move everything into two structs: a Writer that owns a growing byte buffer, and a Reader that walks through a byte slice and keeps track of its position. All your earlier encode and decode functions become methods on these.

Concepts: structs and impl blocks, &self vs &mut self, who owns the buffer, and the standard library's Read and Write traits and Cursor as a reference design to compare yours against.

Learn from:

Book ch. 5 Structs, 10.2 Traits
std docs: std::io, io::Cursor

Done when:

[ ] Every earlier test passes using the new Writer and Reader
[ ] The Reader can tell you how many bytes are left
[ ] No loose encode or decode functions are left in your public API

### M6 · Messages

Build: The real format. Each field is a key (the field number and wire type packed into one varint) followed by its value. Support nested structs (written as length-prefixed blocks) and repeated fields (lists). Define an Encode and a Decode trait and implement them by hand for two example structs, one nested inside the other.

Concepts: enums that carry data (for wire types), exhaustive match, traits as your library's public API, generics with trait bounds (such as encoding a list of anything that implements Encode), and organising a library into modules.

Learn from:

Protobuf encoding guide: the message structure, length-delimited and repeated sections
Book 10.1 Generics, 10.2 Traits, ch. 6 Enums
Rust by Example: Traits

Done when:

[ ] The nested example struct round-trips, including a list field
[ ] Using your M1 viewer, you can point to each field's key, length and value by hand
[ ] Decoding still works if the fields appear in a different order in the bytes

### M7 · Schema evolution

Build: Version 1 and version 2 of the same struct, where v2 adds one field and drops another. Make the decoder skip field numbers it doesn't recognise (using the wire type to know how many bytes to skip) and fill missing fields with defaults.

Concepts: Option, the Default trait, skipping unknown fields, integration tests in a tests/ folder, and the compatibility rules (never reuse a field number, never change a field's type).

Learn from:

DDIA's chapter on encoding and evolution: reread the Protobuf and Avro sections now that you've built one
Protobuf: updating a message type
Book 11.3 Test Organization; std docs: Default

Done when:

[ ] 4 tests pass: v1 reads v1, v2 reads v2, v2 reads v1 data (backward), and v1 reads v2 data (forward)
[ ] You've written a short ADR on how tinywire handles evolution and what it can't handle

### M8 · CLI and benchmarks (finish line)

Build: A tinywire command-line tool with 3 subcommands: encode (JSON to bytes for your example struct), decode (bytes to JSON) and inspect (an annotated dump of any tinywire bytes, reusing your M1 viewer). Then benchmark size and speed against JSON for the same data.

Concepts: having a library and a binary in one package, adding dependencies, serde basics, subcommands with clap, benchmarking (and why you always benchmark with --release).

Learn from:

Book ch. 12 I/O Project, ch. 14 More About Cargo
clap docs (the derive tutorial), serde.rs, serde_json docs
criterion docs for benchmarks

Done when:

[ ] All 3 subcommands work end to end
[ ] The README has a results table (bytes and time vs JSON) and a paragraph explaining the difference
[ ] It's tagged v1.0. The project is done.

Keep these open while you work. Everything else in the plan links into them.

The Rust Programming Language (the Book): your main teacher
Rust by Example: short runnable examples for when the Book's explanation isn't clicking
Rust standard library docs: look up any type or method
Rustlings: small exercises to drill syntax
Protobuf encoding guide: the real-world design tinywire is modelled on
DDIA (2nd edition), encoding and evolution chapter: the why behind the whole project