#!/usr/bin/env bash
# Make the PC's font: the 256 characters of a PC, 8 dots wide, and 8 or 16 high.
#
# The shapes come from Unscii 2.0 by viznut, whose own shapes are in the public domain:
# http://viznut.fi/unscii/. Its variant called "full" has parts under the GPL, so never use that
# one. Unscii lacks four of a PC's characters. Those are drawn here.
set -euo pipefail
cd "$(dirname "$0")/.."

out=crates/pc/font
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT
curl --fail --silent --show-error --location \
  http://viznut.fi/unscii/unscii-8.hex --output "$work/8.hex" \
  http://viznut.fi/unscii/unscii-16.hex --output "$work/16.hex"
shasum -a 256 --check --quiet <<END
03094f7fbab7085cf6a6b624cee61e47e71ce5d0c2f308c2f4436afdc17f776c  $work/8.hex
2642c8b748fa81f24d76772d70c55faa720d98fadfec8133daf89136c5c8bfb1  $work/16.hex
END

# A sun, a house, a turned-around "not" and a middle dot.
cat >>"$work/8.hex" <<'END'
0263C:185A3CE73C5A1800
02302:0010386CC6C6FE00
02310:0000007E60600000
02219:0000001818000000
END
cat >>"$work/16.hex" <<'END'
0263C:0000001818DB3CE73CDB181800000000
02302:0000000010386CC6C6C6FE0000000000
02310:0000000000007E606060000000000000
02219:00000000000000181800000000000000
END

# Which character each byte stands for. 00 to 1F are the pictures that only a screen shows.
characters='
0020 263A 263B 2665 2666 2663 2660 2022 25D8 25CB 25D9 2642 2640 266A 266B 263C
25BA 25C4 2195 203C 00B6 00A7 25AC 21A8 2191 2193 2192 2190 221F 2194 25B2 25BC
0020 0021 0022 0023 0024 0025 0026 0027 0028 0029 002A 002B 002C 002D 002E 002F
0030 0031 0032 0033 0034 0035 0036 0037 0038 0039 003A 003B 003C 003D 003E 003F
0040 0041 0042 0043 0044 0045 0046 0047 0048 0049 004A 004B 004C 004D 004E 004F
0050 0051 0052 0053 0054 0055 0056 0057 0058 0059 005A 005B 005C 005D 005E 005F
0060 0061 0062 0063 0064 0065 0066 0067 0068 0069 006A 006B 006C 006D 006E 006F
0070 0071 0072 0073 0074 0075 0076 0077 0078 0079 007A 007B 007C 007D 007E 2302
00C7 00FC 00E9 00E2 00E4 00E0 00E5 00E7 00EA 00EB 00E8 00EF 00EE 00EC 00C4 00C5
00C9 00E6 00C6 00F4 00F6 00F2 00FB 00F9 00FF 00D6 00DC 00A2 00A3 00A5 20A7 0192
00E1 00ED 00F3 00FA 00F1 00D1 00AA 00BA 00BF 2310 00AC 00BD 00BC 00A1 00AB 00BB
2591 2592 2593 2502 2524 2561 2562 2556 2555 2563 2551 2557 255D 255C 255B 2510
2514 2534 252C 251C 2500 253C 255E 255F 255A 2554 2569 2566 2560 2550 256C 2567
2568 2564 2565 2559 2558 2552 2553 256B 256A 2518 250C 2588 2584 258C 2590 2580
03B1 00DF 0393 03C0 03A3 03C3 00B5 03C4 03A6 0398 03A9 03B4 221E 03C6 03B5 2229
2261 00B1 2265 2264 2320 2321 00F7 2248 00B0 2219 00B7 221A 207F 00B2 25A0 00A0
'
for height in 8 16; do
  awk -F: -v wanted="$(tr '\n' ' ' <<<"$characters")" -v digits=$((height * 2)) '
    { shape[$1] = $2 }
    END {
      count = split(wanted, codes, / +/)
      for (at = 1; at <= count; at++) {
        if (codes[at] == "") continue
        found = shape["0" codes[at]]
        if (length(found) != digits) { print "no shape for " codes[at] > "/dev/stderr"; exit 1 }
        print found
      }
    }' "$work/$height.hex" | xxd -r -p >"$out/8x$height.bin"
done
ls -l "$out"
