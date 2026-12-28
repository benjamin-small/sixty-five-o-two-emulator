# Reads the linker's debug file, then its list of names, and writes down what is
# code and what is data. build-games.sh runs this:
#
#   awk -v ranges=out.code -f code-or-data.awk game.dbg game.names >game.labels
#
# Names come out as "0810 start code", or as "0002 turns 2" for anything else,
# with how many bytes it has. The file of ranges has lines such as "0810-0A2F code", which the tests compare
# with what the debugger finds by itself.

function number(hex,    i, value) {
  value = 0
  for (i = 1; i <= length(hex); i++) value = value * 16 + index("0123456789ABCDEF", substr(hex, i, 1)) - 1
  return value
}

# The value of a field in a line such as "seg id=0,name="CODE",start=0x000801".
function field(name,    from, rest) {
  from = match($0, "[\t,]" name "=")
  if (!from) return ""
  rest = substr($0, from + length(name) + 2)
  sub(/,.*/, "", rest)
  gsub(/"/, "", rest)
  return rest
}

# Where each part of memory ends. A variable goes no further than that.
$1 == "seg" { ends[field("id")] = number(substr(field("start"), 3)) + number(substr(field("size"), 3)) }

$1 == "sym" && field("type") == "lab" {
  limits[number(substr(field("val"), 3))] = ends[field("seg")]
}

# Only the parts that are in the file have code. The first two bytes of it say
# where the rest goes.
$1 == "seg" && field("oname") != "" && field("name") != "HEADER" {
  base[field("id")] = number(substr(field("start"), 3))
}

# A span is what one line of source turned into. The assembler gives data a
# type. Longer ones without a type are whole blocks of source.
$1 == "span" && field("seg") in base {
  first = base[field("seg")] + field("start")
  size = field("size") + 0
  is_data = field("type") != ""
  for (i = 0; i < size; i++) {
    if (is_data) kind[first + i] = "data"
    else if (size <= 3 && !((first + i) in kind)) kind[first + i] = "code"
  }
  if (!is_data && size <= 3) starts[first] = 1
}

FILENAME != ARGV[1] {
  names[++count] = $0
}

END {
  # The others go on until the next name, or the end of their part of memory.
  for (i = count; i > 0; i--) {
    split(names[i], words, " ")
    address = number(words[1])
    if (address != nearest) { next_name = nearest; nearest = address }
    if ((address in starts) && kind[address] == "code") { notes[i] = "code"; continue }
    limit = limits[address]
    if (next_name != "" && next_name < limit) limit = next_name
    notes[i] = limit - address
  }
  for (i = 1; i <= count; i++) print names[i], notes[i]

  for (address = 0; address <= 65536; address++) {
    now = (address in kind) ? kind[address] : ""
    if (now == last) continue
    if (last != "") printf "%04X-%04X %s\n", began, address - 1, last > ranges
    began = address
    last = now
  }
}
