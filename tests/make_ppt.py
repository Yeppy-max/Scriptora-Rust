"""Creează prezentările de probă din tests/ppt/ (python-pptx + LibreOffice pentru formatul vechi .ppt). Se rulează doar când vrei să le refaci."""
import os, subprocess, sys
from pptx import Presentation
from pptx.util import Inches
from pptx.oxml.ns import qn
from lxml import etree
O = os.path.join(os.path.dirname(os.path.abspath(__file__)), "ppt")

def field(sp, kind, txt):
    p = sp.text_frame.paragraphs[0]._p; f = etree.SubElement(p, qn("a:fld")); f.set("id", "{B6F15528-21DE-4FAA-801E-634DDDAF4B2B}"); f.set("type", kind); etree.SubElement(f, qn("a:rPr")).set("lang", "ro-RO"); etree.SubElement(f, qn("a:t")).text = txt
def cantare():
    P = Presentation(); L = P.slide_layouts
    s = P.slides.add_slide(L[0]); s.shapes.title.text = "Cântare de probă"; s.placeholders[1].text = "Autor de probă"
    for t, b in (("Cântare de probă", "Primul rând țâșnește\nal doilea rând, înalt"), ("Refren", "Acesta este refrenul\vîmpărțit cu Shift+Enter"), ("Cântare de probă", "2.\nStrofa a doua,\n\n\ncu rânduri goale"), ("Cântare de probă", "Ultima strofă „între ghilimele”")):
        s = P.slides.add_slide(L[1]); s.shapes.title.text = t; s.placeholders[1].text = b
    x = s.shapes.add_textbox(Inches(8), Inches(7), Inches(1), Inches(.4)); field(x, "slidenum", "5")
    s = P.slides.add_slide(L[1]); s.shapes.title.text = "Ascuns"; s.placeholders[1].text = "Nu trebuie importat"; s._element.set("show", "0")
    s = P.slides.add_slide(L[6])                                                                   # diapozitiv gol
    s = P.slides.add_slide(L[6]); a = s.shapes.add_textbox(Inches(1), Inches(1), Inches(6), Inches(1)); a.text_frame.text = "Casetă de text liberă"
    g = s.shapes.add_group_shape(); b = g.shapes.add_textbox(Inches(1), Inches(3), Inches(6), Inches(1)); b.text_frame.text = "text dintr-un grup"
    P.save(O + "/Cântare_de_probă.pptx")
def titluri():   # multe cântări au versurile puse direct în titlu
    P = Presentation()
    for t in ("Rândul unu\nrândul doi", "Rândul trei\nrândul patru", "Rândul unu\nrândul doi"): P.slides.add_slide(P.slide_layouts[5]).shapes.title.text = t
    P.save(O + "/Versuri în titlu.pptx")
def imagini(): P = Presentation(); P.slides.add_slide(P.slide_layouts[6]); P.save(O + "/Doar imagini.pptx")
def tot_mare():  # multe diapozitive: fișierul .ppt depășește un sector de tabel FAT
    P = Presentation()
    for i in range(150): s = P.slides.add_slide(P.slide_layouts[1]); s.shapes.title.text = "Strofa %d" % (i + 1); s.placeholders[1].text = "Text pentru strofa %d\nși încă un rând" % (i + 1)
    P.save(O + "/Lung.pptx")
os.makedirs(O, exist_ok=True); cantare(); titluri(); imagini(); tot_mare()
subprocess.run(["soffice", "--headless", "--convert-to", "ppt:MS PowerPoint 97", "--outdir", O] + [O + "/" + f for f in os.listdir(O) if f.endswith(".pptx")], check=True, stdout=subprocess.DEVNULL)
for f in ("Lung.pptx", "Doar imagini.ppt", "Versuri în titlu.pptx"): os.remove(O + "/" + f)   # păstrăm doar ce folosește tests/test_plugins.py
