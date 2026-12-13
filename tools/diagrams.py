#!/usr/bin/env python3
"""Generates the documentation diagrams (SVG) in English and Portuguese.

  python3 tools/diagrams.py            write docs/images/diagrams/*.svg
  python3 tools/diagrams.py --png      also render PNG (needs cairosvg)

Diagrams: architecture, decision flow (what the engine does every 15 minutes) and schedule examples.
"""
from __future__ import annotations

import sys
from pathlib import Path
from xml.sax.saxutils import escape

ROOT = Path(__file__).resolve().parent.parent
OUT = ROOT / "docs" / "images" / "diagrams"
FONT = "Segoe UI, Noto Sans, Liberation Sans, Arial, sans-serif"
NAVY, TEAL, TEAL_D, INK, MUTED, LINE = "#0B1F33", "#14B8A6", "#0D9488", "#0B1F33", "#5B7083", "#CBD5E1"
RED, AMBER = "#DC2626", "#B45309"

T = {
    "en": {
        "arch_title": "How Restore Point Manager works",
        "cloud": "Microsoft Intune",
        "profile": "Configuration profile", "profile_s": "Imported Administrative templates",
        "script": "Platform script", "script_s": "Install-RestorePointManager.ps1",
        "report": "Reports", "report_s": "Detection output / device status",
        "device": "Windows 10/11 device",
        "reg": "Policy (registry)", "reg_s": "HKLM\\SOFTWARE\\Policies\\Jornada365\\RestorePointManager",
        "task": "Scheduled task (SYSTEM)", "task_s": "\\Jornada365\\RestorePointManager - boot + 5 min, every 15 min",
        "engine": "Engine", "engine_s": "%ProgramData%\\Jornada365\\RestorePointManager\\RestorePointManager.ps1",
        "wmi": "System Restore (WMI)", "wmi_s": "SystemRestore.CreateRestorePoint",
        "rp": "Restore point", "rp_s": "Intune - 2026-12-12 12:00",
        "state": "State, log and events", "state_s": "HKLM\\SOFTWARE\\Jornada365\\RestorePointManager\\State",
        "reads": "reads", "writes": "writes", "installs": "installs", "runs": "runs", "calls": "calls",
        "flow_title": "What the engine decides every 15 minutes",
        "start": "Task runs (boot + 5 min, every 15 min)",
        "q1": "Policy enabled?", "r1": "NotEnabled",
        "q2": "System Restore turned off by Windows policy?", "r2": "DisabledByWindowsPolicy",
        "q3": "Restore point due? (frequency, catch-up, startup)", "r3": "NotDue",
        "q4": "On battery and \"do not create on battery\"?", "r4": "WaitingForACPower",
        "q5": "Another restore point in the last N minutes?", "r5": "SkippedRecentRestorePoint",
        "a1": "Turn on System Protection (if the policy says so)",
        "a2": "Create restore point (Windows 24 h limit lifted only for this call)",
        "q6": "Created and verified?", "r6": "Failed (event 1001)",
        "a3": "Created (event 1000) - disk limit - retention (event 1002)",
        "yes": "yes", "no": "no",
        "sched_title": "Frequency examples (local time of the device)",
        "s1": "Daily at 12:00", "s2": "Weekly, Monday 08:00", "s3": "Every 6 hours", "s4": "Monthly, day 31",
        "s1n": "device off at noon: created when it comes back", "s2n": "one per week, never twice",
        "s3n": "6 h after the last one (5 min tolerance)", "s4n": "April: 30th (last day of the month)",
        "off": "off",
    },
    "pt": {
        "arch_title": "Como o Restore Point Manager funciona",
        "cloud": "Microsoft Intune",
        "profile": "Perfil de configuração", "profile_s": "Modelos Administrativos importados",
        "script": "Script de plataforma", "script_s": "Install-RestorePointManager.ps1",
        "report": "Relatórios", "report_s": "Saída da detecção / status do dispositivo",
        "device": "Dispositivo Windows 10/11",
        "reg": "Política (registro)", "reg_s": "HKLM\\SOFTWARE\\Policies\\Jornada365\\RestorePointManager",
        "task": "Tarefa agendada (SYSTEM)", "task_s": "\\Jornada365\\RestorePointManager - inicialização + 5 min, a cada 15 min",
        "engine": "Motor", "engine_s": "%ProgramData%\\Jornada365\\RestorePointManager\\RestorePointManager.ps1",
        "wmi": "Restauração do Sistema (WMI)", "wmi_s": "SystemRestore.CreateRestorePoint",
        "rp": "Ponto de restauração", "rp_s": "Intune - 12/12/2026 12:00",
        "state": "Estado, log e eventos", "state_s": "HKLM\\SOFTWARE\\Jornada365\\RestorePointManager\\State",
        "reads": "lê", "writes": "grava", "installs": "instala", "runs": "executa", "calls": "chama",
        "flow_title": "O que o motor decide a cada 15 minutos",
        "start": "A tarefa roda (inicialização + 5 min, a cada 15 min)",
        "q1": "Política habilitada?", "r1": "NotEnabled",
        "q2": "Restauração do Sistema desligada por política do Windows?", "r2": "DisabledByWindowsPolicy",
        "q3": "Ponto devido? (frequência, recuperação, inicialização)", "r3": "NotDue",
        "q4": "Na bateria e \"não criar na bateria\"?", "r4": "WaitingForACPower",
        "q5": "Outro ponto nos últimos N minutos?", "r5": "SkippedRecentRestorePoint",
        "a1": "Ligar a Proteção do Sistema (se a política mandar)",
        "a2": "Criar o ponto (limite de 24 h do Windows liberado só nesta chamada)",
        "q6": "Criado e conferido?", "r6": "Failed (evento 1001)",
        "a3": "Created (evento 1000) - limite de disco - retenção (evento 1002)",
        "yes": "sim", "no": "não",
        "sched_title": "Exemplos de frequência (horário local do dispositivo)",
        "s1": "Diária às 12:00", "s2": "Semanal, segunda 08:00", "s3": "A cada 6 horas", "s4": "Mensal, dia 31",
        "s1n": "desligado ao meio-dia: cria quando voltar", "s2n": "um por semana, nunca dois",
        "s3n": "6 h após o último (tolerância de 5 min)", "s4n": "abril: dia 30 (último dia do mês)",
        "off": "desligado",
    },
}


def text(x, y, s, size=15, fill=INK, weight=400, anchor="start"):
    return (f'<text x="{x}" y="{y}" font-family="{FONT}" font-size="{size}" fill="{fill}" '
            f'font-weight="{weight}" text-anchor="{anchor}">{escape(s)}</text>')


def box(x, y, w, h, title, sub, fill="#FFFFFF", stroke=TEAL, title_fill=INK):
    return (f'<rect x="{x}" y="{y}" width="{w}" height="{h}" rx="12" fill="{fill}" stroke="{stroke}" stroke-width="2"/>'
            + text(x + 16, y + 28, title, 17, title_fill, 700)
            + text(x + 16, y + 52, sub, 13, MUTED))


def arrow(x1, y1, x2, y2, label="", color=TEAL_D, at=None):
    import math
    ang = math.atan2(y2 - y1, x2 - x1)
    ax, ay = x2 - 12 * math.cos(ang), y2 - 12 * math.sin(ang)
    p1 = (ax + 6 * math.sin(ang), ay - 6 * math.cos(ang))
    p2 = (ax - 6 * math.sin(ang), ay + 6 * math.cos(ang))
    s = (f'<line x1="{x1}" y1="{y1}" x2="{ax:.1f}" y2="{ay:.1f}" stroke="{color}" stroke-width="2.5"/>'
         f'<path d="M {x2} {y2} L {p1[0]:.1f} {p1[1]:.1f} L {p2[0]:.1f} {p2[1]:.1f} Z" fill="{color}"/>')
    if label:
        lx, ly = at if at else ((x1 + x2) / 2 + 8, (y1 + y2) / 2 - 6)
        s += text(lx, ly, label, 13, color, 600)
    return s


def svg(w, h, title, body):
    return (f'<svg xmlns="http://www.w3.org/2000/svg" width="{w}" height="{h}" viewBox="0 0 {w} {h}" role="img" '
            f'aria-label="{escape(title)}"><rect width="{w}" height="{h}" fill="#F8FAFC"/>'
            + text(32, 44, title, 24, NAVY, 700) + body + "</svg>\n")


def architecture(t):
    b = []
    b.append(f'<rect x="32" y="72" width="1216" height="150" rx="16" fill="#E6F6F4" stroke="{TEAL}" stroke-opacity="0.5"/>')
    b.append(text(52, 100, t["cloud"], 16, TEAL_D, 700))
    b.append(box(64, 116, 360, 80, t["profile"], t["profile_s"]))
    b.append(box(460, 116, 360, 80, t["script"], t["script_s"]))
    b.append(box(856, 116, 360, 80, t["report"], t["report_s"]))
    b.append(f'<rect x="32" y="262" width="1216" height="420" rx="16" fill="#EEF2F7" stroke="{LINE}"/>')
    b.append(text(52, 290, t["device"], 16, NAVY, 700))
    b.append(box(64, 310, 520, 80, t["reg"], t["reg_s"]))
    b.append(box(640, 310, 576, 80, t["task"], t["task_s"]))
    b.append(box(640, 446, 576, 80, t["engine"], t["engine_s"], fill="#FFFFFF", stroke=NAVY))
    b.append(box(64, 446, 520, 80, t["wmi"], t["wmi_s"]))
    b.append(box(64, 582, 520, 80, t["rp"], t["rp_s"], fill="#CCFBF1", stroke=TEAL_D))
    b.append(box(640, 582, 576, 80, t["state"], t["state_s"]))
    b.append(arrow(244, 196, 244, 308, t["writes"]))
    b.append(arrow(640, 196, 860, 308, t["installs"]))
    b.append(arrow(928, 390, 928, 444, t["runs"]))
    b.append(arrow(640, 466, 588, 392, t["reads"], at=(616, 424)))
    b.append(arrow(640, 506, 588, 506, t["calls"], at=(591, 498)))
    b.append(arrow(324, 526, 324, 580))
    b.append(arrow(928, 526, 928, 580, t["writes"]))
    b.append(f'<path d="M 1216 622 L 1234 622 L 1234 236 L 1036 236" fill="none" stroke="{MUTED}" stroke-width="2.5"/>')
    b.append(arrow(1036, 236, 1036, 198, color=MUTED))
    b.append(text(1100, 230, t["reads"], 13, MUTED, 600))
    return svg(1280, 712, t["arch_title"], "".join(b))


def flow(t):
    b = []
    x, w, h, gap = 200, 520, 46, 22
    y = 76
    b.append(f'<rect x="{x}" y="{y}" width="{w}" height="{h}" rx="23" fill="{NAVY}"/>'
             + text(x + w / 2, y + 29, t["start"], 15, "#FFFFFF", 600, "middle"))
    steps = [("q1", "r1", "no"), ("q2", "r2", "yes"), ("q3", "r3", "no"), ("q4", "r4", "yes"), ("q5", "r5", "yes")]
    for q, r, exit_on in steps:
        b.append(arrow(x + w / 2, y + h, x + w / 2, y + h + gap))
        y += h + gap
        b.append(f'<rect x="{x}" y="{y}" width="{w}" height="{h}" rx="8" fill="#FFFFFF" stroke="{TEAL}" stroke-width="2"/>'
                 + text(x + 18, y + 29, t[q], 15, INK, 600))
        b.append(arrow(x + w, y + h / 2, x + w + 70, y + h / 2, t[exit_on], color=AMBER))
        b.append(f'<rect x="{x + w + 72}" y="{y + 6}" width="300" height="{h - 12}" rx="17" fill="#FEF3C7" stroke="{AMBER}"/>'
                 + text(x + w + 222, y + 29, t[r], 14, AMBER, 700, "middle"))
    for a in ("a1", "a2"):
        b.append(arrow(x + w / 2, y + h, x + w / 2, y + h + gap))
        y += h + gap
        b.append(f'<rect x="{x}" y="{y}" width="{w}" height="{h}" rx="8" fill="#E6F6F4" stroke="{TEAL_D}" stroke-width="2"/>'
                 + text(x + 18, y + 29, t[a], 15, INK, 600))
    b.append(arrow(x + w / 2, y + h, x + w / 2, y + h + gap))
    y += h + gap
    b.append(f'<rect x="{x}" y="{y}" width="{w}" height="{h}" rx="8" fill="#FFFFFF" stroke="{TEAL}" stroke-width="2"/>'
             + text(x + 18, y + 29, t["q6"], 15, INK, 600))
    b.append(arrow(x + w, y + h / 2, x + w + 70, y + h / 2, t["no"], color=RED))
    b.append(f'<rect x="{x + w + 72}" y="{y + 6}" width="300" height="{h - 12}" rx="17" fill="#FEE2E2" stroke="{RED}"/>'
             + text(x + w + 222, y + 29, t["r6"], 14, RED, 700, "middle"))
    b.append(arrow(x + w / 2, y + h, x + w / 2, y + h + gap, t["yes"], at=(x + w / 2 + 10, y + h + 17)))
    y += h + gap
    b.append(f'<rect x="{x}" y="{y}" width="{w}" height="{h}" rx="23" fill="{TEAL_D}"/>'
             + text(x + w / 2, y + 29, t["a3"], 15, "#FFFFFF", 700, "middle"))
    return svg(1280, y + h + 32, t["flow_title"], "".join(b))


def schedule(t):
    b = []
    left, right, top = 300, 1240, 96
    days = 8
    step = (right - left) / days
    for i in range(days + 1):
        xx = left + i * step
        b.append(f'<line x1="{xx:.1f}" y1="{top}" x2="{xx:.1f}" y2="{top + 4 * 110}" stroke="{LINE}" stroke-dasharray="3 5"/>')
    labels = ["D1", "D2", "D3", "D4", "D5", "D6", "D7", "D8"]
    for i, lab in enumerate(labels):
        b.append(text(left + i * step + step / 2, top - 10, lab, 13, MUTED, 600, "middle"))
    rows = [("s1", "s1n"), ("s2", "s2n"), ("s3", "s3n"), ("s4", "s4n")]
    for r, (k, n) in enumerate(rows):
        y = top + 30 + r * 110
        b.append(text(32, y + 6, t[k], 17, INK, 700))
        b.append(text(32, y + 30, t[n], 13, MUTED))
        b.append(f'<line x1="{left}" y1="{y}" x2="{right}" y2="{y}" stroke="{LINE}" stroke-width="2"/>')
        if r == 0:
            for d in range(days):
                cx = left + d * step + step / 2
                if d == 3:
                    b.append(f'<rect x="{cx - step / 2 + 4:.1f}" y="{y - 14}" width="{step / 2 + 10:.1f}" height="28" rx="6" fill="#E2E8F0"/>'
                             + text(cx - step / 4 + 8, y + 5, t["off"], 12, MUTED, 600, "middle"))
                    b.append(f'<circle cx="{cx + step / 3:.1f}" cy="{y}" r="9" fill="{AMBER}"/>')
                else:
                    b.append(f'<circle cx="{cx:.1f}" cy="{y}" r="9" fill="{TEAL_D}"/>')
        elif r == 1:
            for d in (0, 7):
                b.append(f'<circle cx="{left + d * step + step * 0.33:.1f}" cy="{y}" r="9" fill="{TEAL_D}"/>')
        elif r == 2:
            for q in range(days * 4):
                b.append(f'<circle cx="{left + q * step / 4 + step / 8:.1f}" cy="{y}" r="5" fill="{TEAL_D}"/>')
        else:
            b.append(f'<circle cx="{left + 2 * step + step / 2:.1f}" cy="{y}" r="9" fill="{TEAL_D}"/>')
            b.append(text(left + 2 * step + step / 2, y - 16, "30/04", 12, TEAL_D, 700, "middle"))
            b.append(f'<circle cx="{left + 3 * step + step / 2:.1f}" cy="{y}" r="9" fill="#FFFFFF" stroke="{TEAL_D}" stroke-width="2"/>')
            b.append(text(left + 3 * step + step / 2, y - 16, "01/05", 12, MUTED, 600, "middle"))
    return svg(1280, top + 4 * 110 + 20, t["sched_title"], "".join(b))


def main() -> int:
    OUT.mkdir(parents=True, exist_ok=True)
    written = []
    for lang, t in T.items():
        for name, fn in (("architecture", architecture), ("decision-flow", flow), ("schedule-examples", schedule)):
            path = OUT / f"{name}-{lang}.svg"
            path.write_text(fn(t), encoding="utf-8")
            written.append(path)
    if "--png" in sys.argv[1:]:
        import cairosvg  # noqa: PLC0415 - optional dependency
        for path in written:
            cairosvg.svg2png(url=str(path), write_to=str(path.with_suffix(".png")), scale=2)
    for path in written:
        print("wrote", path.relative_to(ROOT))
    return 0


if __name__ == "__main__":
    sys.exit(main())
