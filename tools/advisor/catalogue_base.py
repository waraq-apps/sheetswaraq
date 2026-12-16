"""Helpers for writing the advisor catalogue (see build_catalogue.py)."""

ACTIONS = []


def bi(ar, en):
    return {"ar": ar, "en": en}


def A(ident, ar, en, say, say_en, run, ctx="", kw="", near=""):
    """One action: titles, Arabic and English ways of asking ("a|b|c"), and what it does."""
    a = {"id": ident, "title": bi(ar, en), "ar": say.split("|"), "en": say_en.split("|")}
    if kw:
        a["kw"] = kw.split("|")
    if ctx:
        a["context"] = ctx.split("|")
    if "guide" in run and run.get("planned"):
        a["planned"] = True
    if near:
        a["near"] = near.split("|")
    a["run"] = {k: v for k, v in run.items() if k != "planned"}
    ACTIONS.append(a)


# ---- what an action does ----

def builtin(name):
    return {"builtin": name}


def step(cmd, **params):
    return [cmd, params]


def cmd(command, args=None, **extra):
    """One command, one option."""
    return {"steps": [[command, args or {}]], **extra}


def steps(*list_of_steps, **extra):
    return {"steps": list(list_of_steps), **extra}


def options(*opts, **extra):
    """Two or three ways: each (arabic, english, [steps])."""
    return {"options": [{"title": bi(ar, en), "steps": st} for ar, en, st in opts], **extra}


def formula(f, ar, en, place="fill", params=None, fmt=None):
    r = {"formula": {"f": f, "header": bi(ar, en), "place": place}}
    if fmt:
        r["formula"]["format"] = fmt
    if params:
        r["params"] = params
    return r


def dialog(name, **params):
    r = {"dialog": name}
    if params:
        r["dialogParams"] = params
    return r


def guide(ar, en, planned=False):
    """Steps the user does by hand. `planned`: SheetsWaraq has no command for it yet."""
    r = {"guide": {"ar": ar.split("|"), "en": en.split("|")}}
    if planned:
        r["planned"] = True
    return r


# ---- what an action asks ----

def column(n="a", ar="أي عمود؟", en="Which column?", kind="any"):
    return {"n": n, "type": "column", "kind": kind, "ask": bi(ar, en)}


def number(n="n", ar="كم الرقم؟", en="What number?", choices=()):
    p = {"n": n, "type": "number", "ask": bi(ar, en)}
    if choices:
        p["choices"] = [{"value": v, "label": bi(str(v), str(v))} for v in choices]
    return p


def text(n="text", ar="اكتب النص", en="Type the text", choices=()):
    p = {"n": n, "type": "text", "ask": bi(ar, en)}
    if choices:
        p["choices"] = [{"value": v, "label": bi(v, v)} for v in choices]
    return p


def color(n="color", ar="بأي لون؟", en="Which colour?"):
    return {"n": n, "type": "color", "ask": bi(ar, en)}


def choice(n, ar, en, *choices):
    return {"n": n, "type": "choice", "ask": bi(ar, en), "choices": [{"value": v, "label": bi(a, e)} for v, a, e in choices]}
