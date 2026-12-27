"""Runs code for Oblique: one JSON request per line in, one JSON reply per line out."""

import ast
import contextlib
import io
import json
import sys
import traceback

namespace = {"__name__": "__main__"}


def execute(code):
    tree = ast.parse(code)
    last = None
    if tree.body and isinstance(tree.body[-1], ast.Expr):
        last = tree.body.pop()

    exec(compile(tree, "<cell>", "exec"), namespace)

    if last is not None:
        expression = ast.Expression(last.value)
        value = eval(compile(expression, "<cell>", "eval"), namespace)
        if value is not None:
            print(repr(value))


def run(code):
    output = io.StringIO()
    with contextlib.redirect_stdout(output), contextlib.redirect_stderr(output):
        try:
            execute(code)
        except Exception:
            traceback.print_exc()
        return output.getvalue()


for line in sys.stdin:
    request = json.loads(line)
    reply = {"output": run(request["code"])}
    print(json.dumps(reply), flush=True)
