from pathlib import Path
import re, hashlib, sys

source = Path(sys.argv[1]).read_text(encoding="utf-8-sig")
target = Path("UnKnow_Audit_Kit")
blocks = re.findall(r"^<!-- BEGIN ([A-Za-z0-9_.-]+) (\d+) (lf|crlf) ([0-9a-f]{64}) -->\n(?:~~~~~~\w+\n)?(.*?)\n(?:~~~~~~\n)?<!-- END \1 -->$", source, re.M | re.S)
if len(blocks) != 10 or len({b[0] for b in blocks}) != 10:
    raise ValueError("Brak sekcji lub zduplikowane nazwy")
files = {}
for filename, size, mode, digest, body in blocks:
    if filename in (".", ".."):
        raise ValueError(filename)
    data = (body.replace("\n", "\r\n") if mode == "crlf" else body).encode("utf-8")
    if len(data) != int(size) or hashlib.sha256(data).hexdigest() != digest:
        raise ValueError("Błąd integralności " + filename)
    files[filename] = data
target.mkdir(exist_ok=False)
for filename, data in files.items():
    (target / filename).write_bytes(data)
print("Odtworzono", len(files), "plików w", target)
