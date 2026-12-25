#!/usr/bin/env python3
"""Draws the diagrams of the documentation, in English and Portuguese, in docs/images/diagrams/*.svg.

  python3 tools/diagrams.py && node tools/render-images.mjs diagrams

The second command makes the PNG files that the README and the wiki show.
"""
from pathlib import Path
from xml.sax.saxutils import escape

OUT = Path(__file__).resolve().parent.parent / "docs" / "images" / "diagrams"
FONT = "Segoe UI, Noto Sans, Liberation Sans, Arial, sans-serif"
INK, MUTED, LINE = "#0B1F33", "#5B7083", "#CBD5E1"
TEAL, TEAL_DARK, TEAL_LIGHT = "#14B8A6", "#0D9488", "#E6F6F4"
RED, AMBER = "#DC2626", "#B45309"

POLICY_KEY = r"HKLM\SOFTWARE\Policies\Jornada365\RestorePointManager"
STATE_KEY = r"HKLM\SOFTWARE\Jornada365\RestorePointManager\State"
PROGRAM = r"C:\Program Files\Jornada365\RestorePointManager\RestorePointManager.exe"

TEXTS = {
    "en": {
        "architecture": "How Restore Point Manager works",
        "profile": ("Configuration profile", "Imported Administrative templates (ADMX)"),
        "app": ("Win32 app", "RestorePointManager-x64.intunewin"),
        "reports": ("Reports", "Remediations, events"),
        "device": "Windows 10 or 11 device",
        "policy": "Policy (registry)",
        "task": ("Scheduled task, as SYSTEM", r"\Jornada365\Restore Point Manager: startup + 5 min, every 15 min"),
        "engine": "Engine",
        "windows": ("System Restore", "Windows API: SRSetRestorePointW"),
        "point": ("Restore point", "Intune - 2026-12-24 12:00"),
        "state": "State, log and events",
        "writes": "writes", "installs": "installs", "runs": "runs", "reads": "reads", "calls": "calls",
        "flow": "What the engine decides in each check",
        "start": "The task runs: startup + 5 min, every 15 min",
        "steps": [
            ("Is the policy enabled?", "no", "NotEnabled"),
            ("Does this Windows have System Restore?", "no", "NotSupported"),
            ("Is it turned off by a Windows policy?", "yes", "DisabledByWindowsPolicy"),
            ("Is a restore point due? (schedule, startup, on demand)", "no", "NotDue"),
            ("Did the last attempts fail?", "yes", "Failed, waits 15 min to 6 h"),
            ("On battery, and the policy says to wait?", "yes", "WaitingForACPower"),
            ("Less free space than the minimum?", "yes", "WaitingForDiskSpace"),
            ("Is another restore point recent enough?", "yes", "SkippedRecentRestorePoint"),
        ],
        "protect": "Turn on System Protection and limit its storage, if asked",
        "create": "Create (the 24-hour limit of Windows is lifted for this call)",
        "verify": ("Is the new restore point there?", "no", "Failed (event 1001)", "yes"),
        "created": "Created (event 1000), then retention (event 1002)",
        "schedule": "Examples of frequency, in the local time of the device",
        "rows": [
            ("Daily at 12:00", "off at noon: created when it is back"),
            ("Daily, spread over 6 hours", "each device keeps its own minute"),
            ("Weekly, Monday at 08:00", "one a week"),
            ("Every 6 hours", "6 hours after the last one"),
            ("Monthly, day 31", "shorter month: on its last day"),
        ],
        "off": "off", "last_day": "30 Apr", "next_day": "1 May",
    },
    "pt": {
        "architecture": "Como o Restore Point Manager funciona",
        "profile": ("Perfil de configuração", "Modelos Administrativos importados (ADMX)"),
        "app": ("Aplicativo Win32", "RestorePointManager-x64.intunewin"),
        "reports": ("Relatórios", "Remediações, eventos"),
        "device": "Dispositivo com Windows 10 ou 11",
        "policy": "Política (registro)",
        "task": ("Tarefa agendada, como SYSTEM", r"\Jornada365\Restore Point Manager: início + 5 min, a cada 15 min"),
        "engine": "Motor",
        "windows": ("Restauração do Sistema", "API do Windows: SRSetRestorePointW"),
        "point": ("Ponto de restauração", "Intune - 24/12/2026 12:00"),
        "state": "Estado, log e eventos",
        "writes": "grava", "installs": "instala", "runs": "executa", "reads": "lê", "calls": "chama",
        "flow": "O que o motor decide em cada verificação",
        "start": "A tarefa roda: início + 5 min, a cada 15 min",
        "steps": [
            ("A política está habilitada?", "não", "NotEnabled"),
            ("Este Windows tem Restauração do Sistema?", "não", "NotSupported"),
            ("Ela foi desligada por uma política do Windows?", "sim", "DisabledByWindowsPolicy"),
            ("Há um ponto devido? (horário, início, sob demanda)", "não", "NotDue"),
            ("As últimas tentativas falharam?", "sim", "Failed, espera de 15 min a 6 h"),
            ("Na bateria, e a política manda esperar?", "sim", "WaitingForACPower"),
            ("Menos espaço livre que o mínimo?", "sim", "WaitingForDiskSpace"),
            ("Já existe outro ponto recente?", "sim", "SkippedRecentRestorePoint"),
        ],
        "protect": "Ligar a Proteção do Sistema e limitar o espaço, se pedido",
        "create": "Criar (o limite de 24 h do Windows é suspenso nesta chamada)",
        "verify": ("O novo ponto está lá?", "não", "Failed (evento 1001)", "sim"),
        "created": "Created (evento 1000), depois a retenção (evento 1002)",
        "schedule": "Exemplos de frequência, no horário local do dispositivo",
        "rows": [
            ("Diária às 12:00", "desligado ao meio-dia: cria quando voltar"),
            ("Diária, distribuída em 6 horas", "cada dispositivo mantém o seu minuto"),
            ("Semanal, segunda às 08:00", "um por semana"),
            ("A cada 6 horas", "6 horas depois do último"),
            ("Mensal, dia 31", "mês mais curto: no último dia"),
        ],
        "off": "desligado", "last_day": "30/04", "next_day": "01/05",
    },
}


def text(x, y, content, size=15, fill=INK, weight=400, anchor="start"):
    return (f'<text x="{x}" y="{y}" font-family="{FONT}" font-size="{size}" fill="{fill}" font-weight="{weight}" '
            f'text-anchor="{anchor}">{escape(content)}</text>')


def rect(x, y, w, h, fill="#FFFFFF", stroke=TEAL, radius=12, width=2):
    return (f'<rect x="{x}" y="{y}" width="{w}" height="{h}" rx="{radius}" fill="{fill}" stroke="{stroke}" '
            f'stroke-width="{width}"/>')


def box(x, y, w, title, detail, **style):
    return rect(x, y, w, 80, **style) + text(x + 16, y + 34, title, 17, INK, 700) + text(x + 16, y + 58, detail, 13, MUTED)


def arrow(points, color=TEAL_DARK):
    """A line through the points, with a head at the last one. The last part must be horizontal or vertical."""
    (x1, y1), (x2, y2) = points[-2:]
    dx, dy = (x2 > x1) - (x2 < x1), (y2 > y1) - (y2 < y1)
    points = [*points[:-1], (x2 - 10 * dx, y2 - 10 * dy)]
    line = " ".join(f"{x},{y}" for x, y in points)
    head = f"{x2},{y2} {x2 - 12 * dx - 6 * dy},{y2 - 12 * dy - 6 * dx} {x2 - 12 * dx + 6 * dy},{y2 - 12 * dy + 6 * dx}"
    return (f'<polyline points="{line}" fill="none" stroke="{color}" stroke-width="2.5" stroke-linejoin="round"/>'
            f'<polygon points="{head}" fill="{color}"/>')


def svg(width, height, title, body):
    return (f'<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="{height}" viewBox="0 0 {width} {height}" '
            f'role="img" aria-label="{escape(title)}"><rect width="{width}" height="{height}" fill="#F8FAFC"/>'
            + text(32, 46, title, 24, INK, 700) + "".join(body) + "</svg>\n")


def architecture(t):
    left, right, wide, wider = 64, 640, 480, 576
    return svg(1280, 712, t["architecture"], [
        rect(32, 72, 1216, 150, TEAL_LIGHT, "#8FDDD3", 16, 1),
        text(52, 100, "Microsoft Intune", 16, TEAL_DARK, 700),
        box(left, 116, wide, *t["profile"]),
        box(right, 116, 316, *t["app"]),
        box(980, 116, 220, *t["reports"]),
        rect(32, 262, 1216, 420, "#EEF2F7", LINE, 16, 1),
        text(52, 290, t["device"], 16, INK, 700),
        box(left, 310, wide, t["policy"], POLICY_KEY),
        box(right, 310, wider - 16, *t["task"]),
        box(left, 446, wide, *t["windows"]),
        box(right, 446, wider - 16, t["engine"], PROGRAM, stroke=INK),
        box(left, 582, wide, *t["point"], fill="#CCFBF1", stroke=TEAL_DARK),
        box(right, 582, wider - 16, t["state"], STATE_KEY),
        arrow([(460, 197), (460, 308)]), text(470, 248, t["writes"], 13, TEAL_DARK, 600),
        arrow([(798, 197), (798, 308)]), text(808, 248, t["installs"], 13, TEAL_DARK, 600),
        arrow([(920, 391), (920, 444)]), text(930, 422, t["runs"], 13, TEAL_DARK, 600),
        arrow([(639, 470), (592, 470), (592, 350), (546, 350)]), text(600, 414, t["reads"], 13, TEAL_DARK, 600),
        arrow([(639, 502), (546, 502)]), text(592, 494, t["calls"], 13, TEAL_DARK, 600, "middle"),
        arrow([(304, 527), (304, 580)]),
        arrow([(920, 527), (920, 580)]), text(930, 558, t["writes"], 13, TEAL_DARK, 600),
        arrow([(1201, 622), (1226, 622), (1226, 156), (1202, 156)], MUTED),
    ])


def flow(t):
    x, w, h, step = 150, 560, 46, 66
    middle, side = x + w / 2, x + w + 74
    body = [f'<rect x="{x}" y="76" width="{w}" height="{h}" rx="23" fill="{INK}"/>',
            text(middle, 105, t["start"], 15, "#FFFFFF", 600, "middle")]
    y = 76

    def next_box(label, fill="#FFFFFF", stroke=TEAL):
        nonlocal y
        body.append(arrow([(middle, y + h), (middle, y + step - 1)]))
        y += step
        body.append(rect(x, y, w, h, fill, stroke, 8) + text(x + 18, y + 29, label, 15, INK, 600))

    def way_out(answer, result, color, fill):
        body.append(arrow([(x + w + 1, y + h / 2), (side - 2, y + h / 2)], color))
        body.append(text(x + w + 32, y + h / 2 - 8, answer, 13, color, 600, "middle"))
        body.append(rect(side, y + 6, 290, h - 12, fill, color, 17, 1))
        body.append(text(side + 145, y + 29, result, 14, color, 700, "middle"))

    for question, answer, result in t["steps"]:
        next_box(question)
        way_out(answer, result, *((RED, "#FEE2E2") if result.startswith("Failed") else (AMBER, "#FEF3C7")))
    next_box(t["protect"], TEAL_LIGHT, TEAL_DARK)
    next_box(t["create"], TEAL_LIGHT, TEAL_DARK)
    question, no, result, yes = t["verify"]
    next_box(question)
    way_out(no, result, RED, "#FEE2E2")
    body.append(arrow([(middle, y + h), (middle, y + step - 1)]) + text(middle + 12, y + h + 14, yes, 13, TEAL_DARK, 600))
    y += step
    body.append(f'<rect x="{x}" y="{y}" width="{w}" height="{h}" rx="23" fill="{TEAL_DARK}"/>'
                + text(middle, y + 29, t["created"], 15, "#FFFFFF", 700, "middle"))
    return svg(1130, y + h + 32, t["flow"], body)


def schedule(t):
    left, day, top, height = 380, 108, 100, 92
    days, bottom = 8, top + height * len(t["rows"])
    body = []
    for number in range(days + 1):
        x = left + number * day
        body.append(f'<line x1="{x}" y1="{top}" x2="{x}" y2="{bottom}" stroke="{LINE}" stroke-dasharray="3 5"/>')
        if number < days:
            weekday = f"{number % 7 + 1}"
            body.append(text(x + day / 2, top - 10, weekday if number < 7 else "8", 13, MUTED, 600, "middle"))

    def dot(hours, y, radius=9, fill=TEAL_DARK, **more):
        extra = "".join(f' {name.replace("_", "-")}="{value}"' for name, value in more.items())
        return f'<circle cx="{left + hours * day / 24:.1f}" cy="{y}" r="{radius}" fill="{fill}"{extra}/>'

    for row, (title, detail) in enumerate(t["rows"]):
        y = top + 34 + row * height
        body.append(text(32, y + 2, title, 17, INK, 700) + text(32, y + 24, detail, 13, MUTED))
        body.append(f'<line x1="{left}" y1="{y}" x2="{left + days * day}" y2="{y}" stroke="{LINE}" stroke-width="2"/>')
        if row == 0:
            body.append(f'<rect x="{left + 3 * day + 6}" y="{y - 14}" width="74" height="28" rx="6" fill="#E2E8F0"/>')
            body.append(text(left + 3 * day + 43, y + 5, t["off"], 12, MUTED, 600, "middle"))
            body += [dot(24 * n + 12, y) for n in range(days) if n != 3] + [dot(24 * 3 + 20, y, fill=AMBER)]
        elif row == 1:
            for n in range(days):
                body.append(f'<rect x="{left + n * day + day / 2}" y="{y - 9}" width="{day / 4}" height="18" rx="9" fill="#99E6DC"/>')
                body.append(dot(24 * n + 15.6, y, 6))
        elif row == 2:
            body += [dot(8, y), dot(24 * 7 + 8, y)]
        elif row == 3:
            body += [dot(3 + 6 * n, y, 5) for n in range(days * 4)]
        else:
            body += [dot(24 * 2 + 12, y), text(left + 2.5 * day, y - 16, t["last_day"], 12, TEAL_DARK, 700, "middle")]
            body.append(dot(24 * 3 + 12, y, 8, "#FFFFFF", stroke=LINE, stroke_width=2))
            body.append(text(left + 3.5 * day, y - 16, t["next_day"], 12, MUTED, 600, "middle"))
    return svg(1280, bottom + 16, t["schedule"], body)


for language, texts in TEXTS.items():
    for name, draw in (("architecture", architecture), ("decision-flow", flow), ("schedule-examples", schedule)):
        (OUT / f"{name}-{language}.svg").write_text(draw(texts), encoding="utf-8", newline="\n")
