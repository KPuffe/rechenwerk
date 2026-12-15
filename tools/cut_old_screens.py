# Cuts the old cash book (finance.rs) and the old article list / article dialog (lists.rs);
# both are replaced by the new pages in pages.rs.
import sys

src = sys.argv[1]

fin = src + "/finance.rs"
s = open(fin, encoding="utf-8").read()
a = s.index("    pub fn cashbook_screen(")
b = s.index("    pub fn expenses_screen(")
b = s.rindex("    // ----", a, b)
s = s[:a] + s[b:]
s = s.replace("    fn side_title(&self", "    pub(crate) fn side_title(&self")
open(fin, "w", encoding="utf-8").write(s)

li = src + "/lists.rs"
s = open(li, encoding="utf-8").read()
a = s.index("    pub fn new_article(")
b = s.index("/// Larger text and buttons for the entry forms")
s = s[:a].rstrip() + "\n}\n\n" + s[b:]
open(li, "w", encoding="utf-8").write(s)
print("ok")
