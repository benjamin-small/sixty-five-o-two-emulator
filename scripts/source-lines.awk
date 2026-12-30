# Reads the linker's debug file and writes down which line of source each byte of
# a program's file came from. build-games.sh runs this:
#
#   awk -f source-lines.awk game.dbg >game.lines
#
# First come the source files, one to a line, in the order the assembler read them.
# After an empty line come the bytes: `0002+3 6:17` says that the 3 bytes from 0002 in
# the program's file came from line 17 of source file 6, counting files from 0. What a
# macro made belongs to the line that uses the macro.

# The value of a field in a line such as "seg id=0,name="CODE",start=0x000801".
function field(name,    from, rest) {
  from = match($0, "[\t,]" name "=")
  if (!from) return ""
  rest = substr($0, from + length(name) + 2)
  sub(/,.*/, "", rest)
  gsub(/"/, "", rest)
  return rest
}

$1 == "file" { files[field("id") + 0] = field("name"); file_count++ }

# Type 2 is a line inside a macro.
$1 == "line" && field("span") != "" && field("type") != "2" {
  lines[++line_count] = field("file") + 0 " " field("line") + 0 " " field("span")
}

# Only these parts are in the program's file.
$1 == "seg" && field("oname") != "" { base[field("id")] = field("ooffs") + 0 }

$1 == "span" {
  segment[field("id")] = field("seg")
  start[field("id")] = field("start") + 0
  size[field("id")] = field("size") + 0
}

END {
  for (i = 1; i <= line_count; i++) {
    split(lines[i], words, " ")
    span_count = split(words[3], spans, "+")
    for (j = 1; j <= span_count; j++) {
      id = spans[j]
      if (!(segment[id] in base)) continue
      first = base[segment[id]] + start[id]
      # A block has a span too, around those of the lines in it. The shortest says most.
      for (at = first; at < first + size[id]; at++) {
        if ((at in shortest) && (shortest[at] < size[id] || (shortest[at] == size[id] && line_of[at] > words[2] + 0))) continue
        shortest[at] = size[id]
        file_of[at] = words[1]
        line_of[at] = words[2] + 0
        if (at > last) last = at
      }
    }
  }

  for (i = 0; i < file_count; i++) print files[i]
  print ""
  for (at = 0; at <= last + 1; at++) {
    now = (at in line_of) ? file_of[at] ":" line_of[at] : ""
    if (now == before) continue
    if (before != "") printf "%04X+%d %s\n", began, at - began, before
    began = at
    before = now
  }
}
