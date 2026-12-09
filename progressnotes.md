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