pub struct KnowledgeBase {
    documents: Vec<Document>,
}

pub struct Document {
    id: String,
    filename: String,
    content: String,  // Extracted text
    doc_type: DocumentType,
    uploaded_at: u64,
}

enum DocumentType {
    PDF,
    DOCX,
    TXT,
    Markdown,
}

impl KnowledgeBase {
    pub fn upload_document(&mut self, filename: String, content: Vec<u8>) -> Result<()> {
        // Extract text from file
        let text = self.extract_text(content)?;
        
        self.documents.push(Document {
            id: uuid(),
            filename,
            content: text,
            doc_type: self.detect_type(&filename),
            uploaded_at: ic_cdk::api::time(),
        });
        
        Ok(())
    }
    
    pub fn search(&self, query: &str) -> Vec<DocumentMatch> {
        // Search uploaded docs (in addition to scraped website)
        // Return policy PDFs, product manuals, etc.
    }
}
