"""One value out of a JSON file with comments and trailing commas, which Zed's
settings have: the comments go, strings and all they hold stay."""

import json, re, sys

text, out, i = open(sys.argv[1]).read(), [], 0
while i < len(text):
    c = text[i]
    if c == '"':
        j = i + 1
        while text[j] != '"':
            j += 2 if text[j] == "\\" else 1
        out.append(text[i : j + 1])
        i = j + 1
    elif text.startswith("//", i):
        i = text.find("\n", i)
        i = len(text) if i < 0 else i
    elif text.startswith("/*", i):
        i = text.index("*/", i) + 2
    else:
        out.append(c)
        i += 1
value = json.loads(re.sub(r",(\s*[}\]])", r"\1", "".join(out)))
for key in sys.argv[2:]:
    value = value[key]
print(json.dumps(value))
