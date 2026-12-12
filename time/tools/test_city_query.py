"""Optional developer smoke test; requires only Python's standard SQLite module."""
import re, sqlite3
from pathlib import Path
root = Path(__file__).resolve().parents[1]
cs = (root / "tools/BuildCities.cs").read_text(encoding="utf-8")
rs = (root / "src/cities.rs").read_text(encoding="utf-8")
schema = re.search(r"(CREATE TABLE places\(.*?\);)", cs).group(1)
query = re.search(r'const SQL:&str="(.*?)";', rs).group(1)
conn = sqlite3.connect(":memory:")
conn.executescript(schema + " CREATE INDEX places_name ON places(namekey); CREATE INDEX places_ascii ON places(asciikey);")
rows = [
 (1,"Frederikshavn","Frederikshavn","Denmark","North Denmark","Romance Standard Time",10.53,57.44,23000,"DK"),
 (2,"Paris","Paris","France","Île-de-France","Romance Standard Time",2.35,48.86,2100000,"FR"),
 (3,"Paris","Paris","United States","Texas","Central Standard Time",-95.55,33.66,25000,"US"),
 (4,"Å","A","Norway","Nordland","W. Europe Standard Time",12.98,67.88,100,"NO"),
 (5,"København","Kobenhavn","Denmark","Capital Region","Romance Standard Time",12.57,55.68,600000,"DK"),
 (6,"Paris","Paris","United States","Illinois","Central Standard Time",-87.69,39.61,8000,"US")]
for row in rows:
    conn.execute("insert into places values(?,?,?,?,?,?,?,?,?,?,?,?,?,?)", row+tuple(row[i].lower() for i in [1,2,3,4]))
for q,end,area,want in [("fre","frf","",[1]),("paris","parit","",[2,3,6]),("paris","parit","france",[2]),("paris","parit","illinois",[6]),("paris","parit","île",[2]),("koben","kobeo","dk",[5]),("kø","kù","",[5]),("pa'","pa(","",[])]:
    assert [r[0] for r in conn.execute(query,(q,end,area))] == want, q
single = query.replace("(namekey>=?1 AND namekey<?2 OR asciikey>=?1 AND asciikey<?2)", "(namekey=?1 OR asciikey=?1)")
assert [r[0] for r in conn.execute(single,("å","æ",""))] == [4]
print("9 SQLite query smoke tests passed (fixture data).")
