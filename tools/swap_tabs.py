# Moves the editor tabs "Kunde" and "Artikel" out of editor.rs (now in tabs.rs).
import sys

path = sys.argv[1]
s = open(path, encoding="utf-8").read()
a = s.index("    fn tab_customer(")
b = s.index("    fn preview(")
b = s.rindex("    // ----", a, b)
s = s[:a] + s[b:]
marker = "\n/// Background of the left editor panel in the current colour scheme.\nfn side_panel("
if marker in s:
    s = s[: s.index(marker)] + "\n"
open(path, "w", encoding="utf-8").write(s)
print("ok")
