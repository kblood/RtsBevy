"""One picture of all creatures drawn so far, from their sheets: python art/overview.py [out.png]"""
import json, os, re, sys
from PIL import Image, ImageDraw, ImageFont
R = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..')
ids = re.findall(r'^\| ([a-z]+) \| (?!Name)([^|]+) \|', open(os.path.join(R, 'docs/ROSTER.md'), encoding='utf-8').read(), re.M)
have = [(i, n.strip()) for i, n in ids if os.path.exists(os.path.join(R, 'art/previews', i, 'sheet.png'))]
C, S = 7, 260; rows = -(-len(have) // C); im = Image.new('RGB', (C * S, rows * (S + 22)), (30, 28, 38)); d = ImageDraw.Draw(im); f = ImageFont.load_default(16)
for k, (i, n) in enumerate(have):
    x, y = k % C * S, k // C * (S + 22)
    im.paste(Image.open(os.path.join(R, 'art/previews', i, 'sheet.png')).convert('RGB').crop((352, 18, 704, 352)).resize((S, S - 14), Image.LANCZOS), (x, y))
    d.text((x + S / 2, y + S - 8), n, fill=(240, 225, 170), font=f, anchor='mt')
im.save(sys.argv[1] if len(sys.argv) > 1 else os.path.join(R, 'art/previews/overview.png')); print(len(have), 'of', len(ids))
