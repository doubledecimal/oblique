"""Runs code for Oblique: one JSON request per line in, one JSON reply per line out."""

import ast
import contextlib
import io
import json
import sys
import traceback

namespace = {"__name__": "__main__"}


def execute(code):
    tree = ast.parse(code, "<cell>")
    last = None
    if tree.body and isinstance(tree.body[-1], ast.Expr):
        last = tree.body.pop()

    exec(compile(tree, "<cell>", "exec"), namespace)

    if last is not None:
        expression = ast.Expression(last.value)
        value = eval(compile(expression, "<cell>", "eval"), namespace)
        if value is not None:
            print(repr(value))


def show_error(error):
    frame = error.__traceback__
    while frame is not None and frame.tb_frame.f_code.co_filename != "<cell>":
        frame = frame.tb_next
    traceback.print_exception(error.with_traceback(frame))


def run(code):
    output = io.StringIO()
    with contextlib.redirect_stdout(output), contextlib.redirect_stderr(output):
        try:
            execute(code)
        except Exception as error:
            show_error(error)
        return output.getvalue()


for line in sys.stdin:
    request = json.loads(line)
    reply = {"output": run(request["code"])}
    print(json.dumps(reply), flush=True)
