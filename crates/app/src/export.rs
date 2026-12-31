use std::{fs::File, io::Write, path::Path};

use timetable_domain::{event_subject_names, Break, Event, Room, Teacher};
use zip::{write::SimpleFileOptions, ZipWriter};

pub fn write_pdf(
    path: &Path,
    events: &[Event],
    teachers: &[Teacher],
    rooms: &[Room],
    breaks: &[Break],
) -> Result<(), String> {
    let mut lines = vec![
        "BT".to_string(),
        "/F1 14 Tf".to_string(),
        "72 760 Td".to_string(),
    ];
    add_pdf_text(&mut lines, "School Timetable");
    lines.push("/F1 10 Tf".to_string());
    lines.push("0 -28 Td".to_string());
    add_pdf_text(&mut lines, "Events");
    for event in events {
        lines.push("0 -18 Td".to_string());
        add_pdf_text(
            &mut lines,
            &format!(
                "{} | Day {} | {}-{} | {}",
                event.title,
                event.day_index + 1,
                event.start,
                event.end,
                event_subject_names(event).join(", ")
            ),
        );
    }
    lines.push("0 -28 Td".to_string());
    add_pdf_text(&mut lines, "Teachers");
    for teacher in teachers {
        lines.push("0 -18 Td".to_string());
        add_pdf_text(&mut lines, &teacher.name);
    }
    lines.push("0 -28 Td".to_string());
    add_pdf_text(&mut lines, "Rooms");
    for room in rooms {
        lines.push("0 -18 Td".to_string());
        add_pdf_text(&mut lines, &room.name);
    }
    lines.push("0 -28 Td".to_string());
    add_pdf_text(&mut lines, "Breaks");
    for day_break in breaks {
        lines.push("0 -18 Td".to_string());
        add_pdf_text(
            &mut lines,
            &format!("{} {}-{}", day_break.label, day_break.start, day_break.end),
        );
    }
    lines.push("ET".to_string());
    let stream = lines.join("\n");

    let mut pdf = Vec::new();
    pdf.extend_from_slice(b"%PDF-1.4\n");
    let mut offsets = [0usize; 6];

    offsets[1] = pdf.len();
    pdf.extend_from_slice(b"1 0 obj\n<< /Type /Catalog /Pages 2 0 R >>\nendobj\n");
    offsets[2] = pdf.len();
    pdf.extend_from_slice(b"2 0 obj\n<< /Type /Pages /Kids [3 0 R] /Count 1 >>\nendobj\n");
    offsets[3] = pdf.len();
    pdf.extend_from_slice(b"3 0 obj\n<< /Type /Page /Parent 2 0 R /MediaBox [0 0 612 792] /Resources << /Font << /F1 4 0 R >> >> /Contents 5 0 R >>\nendobj\n");
    offsets[4] = pdf.len();
    pdf.extend_from_slice(
        b"4 0 obj\n<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>\nendobj\n",
    );
    offsets[5] = pdf.len();
    pdf.extend_from_slice(
        format!(
            "5 0 obj\n<< /Length {} >>\nstream\n{}\nendstream\nendobj\n",
            stream.len(),
            stream
        )
        .as_bytes(),
    );

    let xref = pdf.len();
    pdf.extend_from_slice(format!("xref\n0 6\n0000000000 65535 f \n{:010} 00000 n \n{:010} 00000 n \n{:010} 00000 n \n{:010} 00000 n \n{:010} 00000 n \n",
        offsets[1], offsets[2], offsets[3], offsets[4], offsets[5]).as_bytes());
    pdf.extend_from_slice(
        format!(
            "trailer\n<< /Size 6 /Root 1 0 R >>\nstartxref\n{}\n%%EOF\n",
            xref
        )
        .as_bytes(),
    );

    let mut file = File::create(path).map_err(|error| error.to_string())?;
    file.write_all(&pdf).map_err(|error| error.to_string())
}

fn add_pdf_text(lines: &mut Vec<String>, text: &str) {
    let escaped = text
        .replace('\\', "\\\\")
        .replace('(', "\\(")
        .replace(')', "\\)");
    lines.push(format!("({escaped}) Tj"));
}

pub fn write_docx(
    path: &Path,
    events: &[Event],
    teachers: &[Teacher],
    rooms: &[Room],
) -> Result<(), String> {
    let file = File::create(path).map_err(|error| error.to_string())?;
    let mut zip = ZipWriter::new(file);
    let options = SimpleFileOptions::default();

    zip.start_file("[Content_Types].xml", options)
        .map_err(|error| error.to_string())?;
    zip.write_all(br#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types">
<Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/>
<Default Extension="xml" ContentType="application/xml"/>
<Override PartName="/word/document.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml"/>
</Types>"#).map_err(|error| error.to_string())?;

    zip.start_file("_rels/.rels", options)
        .map_err(|error| error.to_string())?;
    zip.write_all(br#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
<Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="word/document.xml"/>
</Relationships>"#).map_err(|error| error.to_string())?;

    let mut body = String::from(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main"><w:body>"#,
    );
    push_docx_paragraph(&mut body, "School Timetable", true);
    push_docx_paragraph(&mut body, "Lessons", true);
    for event in events {
        push_docx_paragraph(
            &mut body,
            &format!(
                "{} — Day {} — {}–{} — {}",
                event.title,
                event.day_index + 1,
                event.start,
                event.end,
                event_subject_names(event).join(", ")
            ),
            false,
        );
    }
    push_docx_paragraph(&mut body, "Teachers", true);
    for teacher in teachers {
        push_docx_paragraph(&mut body, &teacher.name, false);
    }
    push_docx_paragraph(&mut body, "Rooms", true);
    for room in rooms {
        push_docx_paragraph(&mut body, &room.name, false);
    }
    body.push_str(r#"<w:sectPr/></w:body></w:document>"#);

    zip.start_file("word/document.xml", options)
        .map_err(|error| error.to_string())?;
    zip.write_all(body.as_bytes())
        .map_err(|error| error.to_string())?;
    zip.finish().map_err(|error| error.to_string())?;
    Ok(())
}

fn push_docx_paragraph(body: &mut String, text: &str, bold: bool) {
    let escaped = text
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;");
    body.push_str("<w:p><w:r>");
    if bold {
        body.push_str("<w:rPr><w:b/></w:rPr>");
    }
    body.push_str(&format!(
        "<w:t xml:space=\"preserve\">{escaped}</w:t></w:r></w:p>"
    ));
}
