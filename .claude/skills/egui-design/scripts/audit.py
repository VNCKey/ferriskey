#!/usr/bin/env python3
"""Auditoría de diseño para proyectos egui: mide consistencia sin abrir la ventana.

Uso (desde la raíz del repo):  python3 .claude/skills/egui-design/scripts/audit.py [--src src] [--theme src/ui/theme.rs]

Comprueba:
  1. Colores escritos a mano fuera del tema y casi duplicados entre ellos.
  2. Tamaños de fuente sueltos (`.size(N)`) y los que difieren menos de 1 px.
  3. Emojis usados en la interfaz (se dibujan con una fuente de respaldo).
  4. Contraste texto/fondo de los colores definidos en el tema (WCAG).
"""
import argparse
import collections
import itertools
import pathlib
import re

COLOR_RE = re.compile(r"Color32::from_rgb\(\s*(\d+)\s*,\s*(\d+)\s*,\s*(\d+)\s*\)")
SIZE_RE = re.compile(r"\.size\(\s*([0-9]+(?:\.[0-9]+)?)\s*\)")
CONST_RE = re.compile(r"pub const (\w+): Color32 = Color32::from_rgb\(\s*(\d+)\s*,\s*(\d+)\s*,\s*(\d+)\s*\)")
EMOJI_RE = re.compile("[\U0001F300-\U0001FAFF☀-➿⭐✅❌️]")


def luminance(rgb):
    def channel(c):
        c /= 255
        return c / 12.92 if c <= 0.03928 else ((c + 0.055) / 1.055) ** 2.4
    r, g, b = map(channel, rgb)
    return 0.2126 * r + 0.7152 * g + 0.0722 * b


def contrast(a, b):
    la, lb = sorted((luminance(a), luminance(b)), reverse=True)
    return (la + 0.05) / (lb + 0.05)


def near(a, b, tolerance):
    return a != b and max(abs(x - y) for x, y in zip(a, b)) <= tolerance


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--src", default="src")
    ap.add_argument("--theme", default="src/ui/theme.rs")
    args = ap.parse_args()
    src, theme = pathlib.Path(args.src), pathlib.Path(args.theme)

    colors, sizes, emojis = collections.Counter(), collections.Counter(), collections.Counter()
    for path in sorted(src.rglob("*.rs")):
        if "bin" in path.parts or path.resolve() == theme.resolve():
            continue
        text = path.read_text(encoding="utf-8", errors="replace")
        for m in COLOR_RE.finditer(text):
            colors[tuple(map(int, m.groups()))] += 1
        for m in SIZE_RE.finditer(text):
            sizes[float(m.group(1))] += 1
        # Contenido didáctico (retos, teoría) no es interfaz: se cuenta aparte.
        area = "contenido de sesiones" if "challenges" in path.name else path.parts[1] if len(path.parts) > 1 else "."
        emojis[area] += len(EMOJI_RE.findall(text))

    print("== 1. Colores fuera del tema ==")
    print(f"  {sum(colors.values())} usos, {len(colors)} valores distintos")
    pairs = [(a, b) for a, b in itertools.combinations(sorted(colors), 2) if near(a, b, 12)]
    print(f"  {len(pairs)} pares casi idénticos (diferencia <= 12 por canal), p. ej.:")
    for a, b in sorted(pairs, key=lambda p: -(colors[p[0]] + colors[p[1]]))[:8]:
        print(f"    {a} x{colors[a]}  ~  {b} x{colors[b]}")
    print("  más repetidos (candidatos a token):")
    for rgb, n in colors.most_common(8):
        print(f"    {rgb} x{n}")

    print("\n== 2. Tamaños de fuente sueltos ==")
    print(f"  {sum(sizes.values())} usos, {len(sizes)} tamaños distintos")
    ordered = sorted(sizes)
    close = [(a, b) for a, b in zip(ordered, ordered[1:]) if b - a < 1]
    print(f"  {len(close)} pares que difieren menos de 1 px: {close[:8]}")
    print("  más usados:", ", ".join(f"{s:g}px x{n}" for s, n in sizes.most_common(8)))

    print("\n== 3. Emojis en el código (por zona) ==")
    for area, n in emojis.most_common():
        if n:
            print(f"  {area}: {n}")

    print("\n== 4. Contraste de la paleta del tema ==")
    if theme.exists():
        palette = {m.group(1): tuple(map(int, m.groups()[1:])) for m in CONST_RE.finditer(theme.read_text())}
        texts = {k: v for k, v in palette.items() if k.startswith(("TEXT", "ORANGE", "CYAN", "GREEN"))}
        bgs = {k: v for k, v in palette.items() if k.startswith("BG")}
        for t, tv in texts.items():
            for b, bv in bgs.items():
                ratio = contrast(tv, bv)
                if ratio < 4.5:
                    print(f"  {t} sobre {b}: {ratio:.1f}:1  (< 4.5:1 para texto normal)")
        print("  (solo se listan los pares por debajo de 4.5:1)")
    else:
        print(f"  no existe {theme}")


if __name__ == "__main__":
    main()
