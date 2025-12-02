//! Document parsing module for PDF, DOCX, and TXT files
//! All parsing happens in WASM for consistent cross-platform behavior

use wasm_bindgen::prelude::*;
use serde::{Deserialize, Serialize};
use std::io::{Cursor, Read};

/// Parsed page from a document
#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct ParsedPage {
    pub page_number: u32,
    pub text: String,
}

/// Result of parsing a document
#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct ParsedDocument {
    pub file_name: String,
    pub file_type: String,
    pub pages: Vec<ParsedPage>,
    pub total_pages: u32,
}

/// Document parser that handles PDF, DOCX, and TXT files
#[wasm_bindgen]
pub struct DocumentParser {
    virtual_page_size: usize,
}

#[wasm_bindgen]
impl DocumentParser {
    #[wasm_bindgen(constructor)]
    pub fn new(virtual_page_size: Option<usize>) -> DocumentParser {
        DocumentParser {
            virtual_page_size: virtual_page_size.unwrap_or(3000),
        }
    }

    #[wasm_bindgen]
    pub fn parse(&self, data: &[u8], file_name: &str) -> Result<JsValue, JsValue> {
        let extension = file_name.split('.').last().unwrap_or("").to_lowercase();

        let result = match extension.as_str() {
            "pdf" => self.parse_pdf(data, file_name),
            "docx" => self.parse_docx(data, file_name),
            "txt" | "md" | "csv" => self.parse_txt(data, file_name),
            _ => Err(format!("Unsupported file type: {}", extension)),
        };

        match result {
            Ok(doc) => {
                let json = serde_json::to_string(&doc)
                    .map_err(|e| JsValue::from_str(&format!("Serialization error: {}", e)))?;
                Ok(JsValue::from_str(&json))
            }
            Err(e) => Err(JsValue::from_str(&e)),
        }
    }

    fn parse_pdf(&self, data: &[u8], file_name: &str) -> Result<ParsedDocument, String> {
        use lopdf::Document;

        let doc = Document::load_mem(data)
            .map_err(|e| format!("PDF parsing error: {:?}", e))?;

        let mut pages = Vec::new();
        let num_pages = doc.get_pages().len() as u32;

        let mut page_ids: Vec<_> = doc.get_pages().into_iter().collect();
        page_ids.sort_by_key(|(num, _)| *num);

        for (page_num, _page_id) in page_ids {
            let page_text = doc.extract_text(&[page_num]).unwrap_or_default();
            let cleaned_text = self.clean_pdf_text(&page_text);
            pages.push(ParsedPage { page_number: page_num, text: cleaned_text });
        }

        Ok(ParsedDocument {
            file_name: file_name.to_string(),
            file_type: "pdf".to_string(),
            total_pages: num_pages,
            pages,
        })
    }

    fn clean_pdf_text(&self, text: &str) -> String {
        let mut result = String::new();
        let mut prev_newline = false;
        let mut prev_space = false;

        for ch in text.chars() {
            match ch {
                '\n' | '\r' => {
                    if !prev_newline { result.push('\n'); prev_newline = true; }
                    prev_space = false;
                }
                ' ' | '\t' => {
                    if !prev_space && !prev_newline { result.push(' '); prev_space = true; }
                }
                _ => {
                    result.push(ch);
                    prev_newline = false;
                    prev_space = false;
                }
            }
        }
        result.trim().to_string()
    }

    fn parse_docx(&self, data: &[u8], file_name: &str) -> Result<ParsedDocument, String> {
        use zip::ZipArchive;

        let cursor = Cursor::new(data);
        let mut archive = ZipArchive::new(cursor).map_err(|e| format!("Invalid DOCX: {}", e))?;

        let mut xml = String::new();
        {
            let mut f = archive.by_name("word/document.xml").map_err(|e| format!("No document.xml: {}", e))?;
            f.read_to_string(&mut xml).map_err(|e| format!("Read error: {}", e))?;
        }

        let text = self.extract_docx_text(&xml)?;
        let pages = self.split_virtual_pages(&text);

        Ok(ParsedDocument {
            file_name: file_name.to_string(),
            file_type: "docx".to_string(),
            total_pages: pages.len() as u32,
            pages,
        })
    }

    fn extract_docx_text(&self, xml: &str) -> Result<String, String> {
        use quick_xml::Reader;
        use quick_xml::events::Event;

        let mut reader = Reader::from_str(xml);
        reader.trim_text(true);

        let mut text = String::new();
        let mut in_t = false;
        let mut para = String::new();
        let mut buf = Vec::new();

        loop {
            match reader.read_event_into(&mut buf) {
                Ok(Event::Start(e)) => match e.name().as_ref() {
                    b"w:t" => in_t = true,
                    b"w:p" => para.clear(),
                    _ => {}
                },
                Ok(Event::End(e)) => match e.name().as_ref() {
                    b"w:t" => in_t = false,
                    b"w:p" => { if !para.is_empty() { text.push_str(&para); text.push_str("\n\n"); } }
                    _ => {}
                },
                Ok(Event::Text(e)) => {
                    if in_t {
                        let d = e.unescape().map_err(|e| format!("XML error: {}", e))?;
                        para.push_str(&d);
                        para.push(' ');
                    }
                }
                Ok(Event::Eof) => break,
                Err(e) => return Err(format!("XML parse error: {}", e)),
                _ => {}
            }
            buf.clear();
        }
        Ok(text)
    }

    fn parse_txt(&self, data: &[u8], file_name: &str) -> Result<ParsedDocument, String> {
        let text = String::from_utf8(data.to_vec())
            .unwrap_or_else(|_| data.iter().map(|&b| b as char).collect());
        let pages = self.split_virtual_pages(&text);
        let ext = file_name.split('.').last().unwrap_or("txt").to_lowercase();

        Ok(ParsedDocument {
            file_name: file_name.to_string(),
            file_type: ext,
            total_pages: pages.len() as u32,
            pages,
        })
    }

    fn split_virtual_pages(&self, text: &str) -> Vec<ParsedPage> {
        let paras: Vec<&str> = text.split("\n\n").filter(|p| !p.trim().is_empty()).collect();
        let mut pages = Vec::new();
        let mut current = String::new();
        let mut num = 1u32;

        for para in paras {
            if current.len() + para.len() > self.virtual_page_size && !current.is_empty() {
                pages.push(ParsedPage { page_number: num, text: current.trim().to_string() });
                num += 1;
                current = String::new();
            }
            current.push_str(para);
            current.push_str("\n\n");
        }

        if !current.trim().is_empty() {
            pages.push(ParsedPage { page_number: num, text: current.trim().to_string() });
        }
        if pages.is_empty() {
            pages.push(ParsedPage { page_number: 1, text: text.trim().to_string() });
        }
        pages
    }

    #[wasm_bindgen]
    pub fn detect_file_type(data: &[u8]) -> String {
        if data.len() < 4 { return "unknown".to_string(); }
        if data.starts_with(b"%PDF") { return "pdf".to_string(); }
        if data.starts_with(b"PK\x03\x04") {
            if let Ok(mut a) = zip::ZipArchive::new(Cursor::new(data)) {
                if a.by_name("word/document.xml").is_ok() { return "docx".to_string(); }
            }
            return "zip".to_string();
        }
        "txt".to_string()
    }

    #[wasm_bindgen]
    pub fn supported_extensions() -> JsValue {
        JsValue::from_str(r#"["pdf","docx","txt","md","csv"]"#)
    }
}
