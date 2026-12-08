#!/usr/bin/env python3
"""Build onb_varieties.json: how people speak each onboarding language.

For every language in onb_modeldata.json "picks":
  dialects  sibling varieties under the same ISO 639-3 macrolanguage, with Omnilingual's
            published character error rate where one exists (directional: small test sets)
  regions   countries it is spoken in, Apple dictation regions first (accent choice)
  scripts   writing systems Omnilingual can output, when there is more than one

Source: docs/study/06-language-registry.json. Run: python3 gen_varieties.py
"""
import json
from pathlib import Path

HERE = Path(__file__).parent
REG = json.loads((HERE.parent / 'study' / '06-language-registry.json').read_text())
PICKS = json.loads((HERE / 'onb_modeldata.json').read_text())['picks']

by_code = {r['code']: r for r in REG}
by_iso1 = {}
for r in REG:
    if r.get('iso639_1'):
        # Prefer the entry the app already recommends (e.g. ar -> arb, not a dialect).
        cur = by_iso1.get(r['iso639_1'])
        if cur is None or (r.get('in_app_catalog') and not cur.get('in_app_catalog')) or (r.get('tier', 9) < cur.get('tier', 9)):
            by_iso1[r['iso639_1']] = r

members = {}
for r in REG:
    if r.get('macrolanguage') and r.get('status', 'living') == 'living':
        members.setdefault(r['macrolanguage'], []).append(r)

# Chinese is a special case: Mandarin is the language; Cantonese is its own pick in the app.
SKIP_DIALECTS = {'zh', 'yue'}

# Per-dialect CER from the Omnilingual paper, as tabled in docs/study/06-every-language.md [R1].
PAPER_CER = {'arb': 2.4, 'ary': 4.2, 'acw': 4.6, 'ayp': 7.8, 'aec': 8.9, 'arz': 9.9, 'ayl': 10.6, 'apc': 11.5,
             'acm': 14.7, 'apd': 14.9, 'aeb': 20.1, 'arq': 28.3, 'ars': 38.9, 'afb': 41.8}

# Arabic names for the Arabic dialects (the registry has none).
AR_NATIVE = {'ary': 'المغربية (الدارجة)', 'acw': 'الحجازية', 'ayp': 'شمال الرافدين', 'aec': 'الصعيدية', 'arz': 'المصرية',
             'ayl': 'الليبية', 'apc': 'الشامية', 'acm': 'العراقية', 'apd': 'السودانية', 'aeb': 'التونسية', 'arq': 'الجزائرية',
             'ars': 'النجدية', 'afb': 'الخليجية', 'aao': 'الجزائرية الصحراوية', 'abh': 'الطاجيكية', 'abv': 'البحرانية',
             'shu': 'التشادية', 'ssh': 'الشحية', 'acq': 'التعزية العدنية', 'ayh': 'الحضرمية', 'acx': 'العمانية', 'ayn': 'الصنعانية', 'acy': 'القبرصية', 'avl': 'البدوية الشرقية', 'auz': 'الأوزبكية'}

def cer(r):
    if r['code'] in PAPER_CER:
        return PAPER_CER[r['code']]
    om = r.get('omnilingual') or []
    vals = [o['cer'] for o in om if o.get('cer') is not None]
    return min(vals) if vals else None

def apple_regions(r):
    loc = r.get('apple_locale') or {}
    out = []
    for v in loc.values():
        for tag in v if isinstance(v, list) else [v]:
            part = tag.split('-')[-1]
            if len(part) == 2 and part.isupper() and part not in out:
                out.append(part)
    return out

out = {}
for iso1 in PICKS:
    r = by_iso1.get(iso1)
    if not r:
        out[iso1] = {'dialects': [], 'regions': [], 'apple': [], 'scripts': []}
        continue
    macro = r.get('macrolanguage')
    dialects = []
    if macro and iso1 not in SKIP_DIALECTS:
        for m in members.get(macro, []):
            if m['code'] == r['code'] or m.get('modality') == 'signed':
                continue
            c = cer(m)
            dialects.append({'code': m['code'], 'en': m['name_en'], 'native': AR_NATIVE.get(m['code']) or m.get('name_native') or '', 'cer': c})
        dialects.sort(key=lambda d: (d['cer'] is None, d['cer'] if d['cer'] is not None else 0))
        dialects = dialects[:16]
    apple = apple_regions(r)
    regions = apple + [c for c in (r.get('countries') or []) if c not in apple]
    scripts = sorted({o['id'].split('_')[1] for o in (r.get('omnilingual') or []) if '_' in o['id']})
    out[iso1] = {
        'base': r['code'], 'baseCer': cer(r),
        'dialects': dialects,
        'regions': regions[:16], 'apple': apple,
        'scripts': scripts if len(scripts) > 1 else [],
    }

(HERE / 'onb_varieties.json').write_text(json.dumps(out, ensure_ascii=False, separators=(',', ':')))
with_d = sum(1 for v in out.values() if v['dialects'])
with_r = sum(1 for v in out.values() if len(v['regions']) > 1)
with_s = sum(1 for v in out.values() if v['scripts'])
print(f"{len(out)} languages; dialects for {with_d}, several regions for {with_r}, several scripts for {with_s}")
print('ar:', [d['en'] for d in out['ar']['dialects']])
print('en regions:', out['en']['regions'], 'apple:', out['en']['apple'])
print('size', (HERE / 'onb_varieties.json').stat().st_size)
