### M1 · Byte viewer

Build: A small command-line tool that reads any file and prints the offset, 16 bytes per line in hex, and the ASCII text alongside, like xxd. You'll reuse it to look at your own encoded output later.

Concepts: Vec<u8> and byte slices, reading files, Result and the ? operator, iterating in chunks, hex formatting, command-line arguments.

Learn from:

Book 4.3 Slices, 8.1 Vectors, ch. 9 Error Handling, 12.1 Command Line Arguments
std docs: fs::read, slice chunks, std::fmt (the hex formatting part)

Done when:

[ ] The output matches xxd on 3 different files
[ ] A bad file path prints a friendly error instead of panicking 