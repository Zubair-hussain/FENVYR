# Parses Python files with ast.parse. Nothing in them is ever executed.
import ast, json, sys, warnings
warnings.simplefilter("ignore")
for path in sys.stdin.buffer.read().decode("utf-8").split("\n"):
    if not path:
        continue
    try:
        with open(path, "rb") as f:
            ast.parse(f.read(), path)
    except (SyntaxError, ValueError) as e:
        sys.stdout.write(json.dumps({"file": path, "line": getattr(e, "lineno", 1) or 1,
            "col": getattr(e, "offset", 1) or 1, "message": getattr(e, "msg", None) or str(e)}) + "\n")
    except (OSError, RecursionError, MemoryError):
        pass
