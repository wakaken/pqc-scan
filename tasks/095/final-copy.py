"""Reviewed presentation-only reconciliation, executed after v1 gates exit."""
from pathlib import Path
import json,hashlib
ROOT=Path(__file__).resolve().parents[2];OUT=ROOT/'tasks/095/evidence/20261206-examples-01'
def sha(p):return hashlib.sha256(p.read_bytes()).hexdigest()
p=ROOT/'knowledge/curated/messages/reference-java-node.yml'
original=p.read_bytes();(OUT/'messages-before-final-copy.json').write_bytes(original)
rows=json.loads(original)
for row in rows:
 b=row['body'];fields=b['fields'];locale=b['language']
 if fields['example.language']=='javascript':
  fields['remediation.prerequisites']+=(' JavaScript例はCommonJS形式の.cjsファイルとして保存してください。' if locale=='ja' else ' Save the JavaScript example as a CommonJS .cjs file.')
 fields['rationale']=('認識したRSA署名APIへの参照に対する移行候補です。実際の配備環境と相互運用性の確認が必要です。' if locale=='ja' else 'A migration candidate for the recognized RSA signature API reference. Confirm the deployed environment and interoperability.')
 b['steps']=[fields['remediation.prerequisites'],fields['remediation.cautions'],fields['remediation.validation']]
p.write_text(json.dumps(rows,ensure_ascii=False,indent=2)+'\n')
p=ROOT/'knowledge/README.md';(OUT/'knowledge-readme-before-final-copy.md').write_bytes(p.read_bytes())
s=p.read_text().replace('The bundled\n0.6.1 data edition does not admit new working examples; assessment catalog/model\nversions and the existing record admissions remain unchanged.','''This contract alone does not admit working examples. The bundled 0.6.1 edition
now includes the six Java/Node references independently reviewed and executed in
[task095](../tasks/095/RESULTS.md). Assessment catalog/model versions and earlier
record admissions remain unchanged.''').replace('execution or raises assurance. Existing recipe selection is unchanged here.','execution or raises assurance. Task093 introduced these facts without admitting\nworking recipes; task095 uses the bounded Java extension described above.')
p.write_text(s)
# Keep the source-generating maintenance script consistent with the final data.
p=ROOT/'tasks/095/author-knowledge.py';s=p.read_text().replace("steps=[validation]","steps=[prereq,caution,validation]")
s=s.replace("caution=('新しい", "if lang=='javascript': prereq+=(' JavaScript例はCommonJS形式の.cjsファイルとして保存してください。' if ja else ' Save the JavaScript example as a CommonJS .cjs file.')\n   caution=('新しい")
s=s.replace('認識したRSA署名の移行候補です。','認識したRSA署名APIへの参照に対する移行候補です。').replace('A migration candidate for the recognized RSA signing use.','A migration candidate for the recognized RSA signature API reference.')
p.write_text(s)
(OUT/'final-copy-change.json').write_text(json.dumps({'beforeMessageSha256':hashlib.sha256(original).hexdigest(),'afterMessageSha256':sha(ROOT/'knowledge/curated/messages/reference-java-node.yml'),'change':'Message.steps exposes existing prerequisites/cautions/validation in existing writers; JS prerequisites additionally name .cjs/CommonJS. Code/operation references/recipe digests unchanged; README reconciles actual admission.'},indent=2)+'\n')
