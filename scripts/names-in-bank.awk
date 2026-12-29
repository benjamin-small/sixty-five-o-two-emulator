# Lists the names in one bank of an NES cartridge, as "8011 move", from the
# linker's debug file. Those of `fixed_bank` include everything in memory. A bank
# has `bank_size` bytes, and the file has 16 before the first.
# build-games.sh runs this.

function field(name,    from, rest) {
  from = match($0, "[\t,]" name "=")
  if (!from) return ""
  rest = substr($0, from + length(name) + 2)
  sub(/,.*/, "", rest)
  gsub(/"/, "", rest)
  return rest
}

$1 == "seg" {
  its_bank = field("oname") == "" ? fixed_bank : field("ooffs") + 0 < 16 ? "none" : int((field("ooffs") - 16) / bank_size)
  if (its_bank == bank) here[field("id")] = 1
}

$1 == "sym" { symbols[++count] = $0 }

END {
  for (i = 1; i <= count; i++) {
    $0 = symbols[i]
    name = field("name")
    if (field("type") != "lab" || !(field("seg") in here) || name !~ /^[a-z][a-z0-9_]*$/) continue
    value = substr(field("val"), 3)
    while (length(value) < 4) value = "0" value
    print value, name
  }
}
