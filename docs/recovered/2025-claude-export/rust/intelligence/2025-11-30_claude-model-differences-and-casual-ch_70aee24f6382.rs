// Build context for LLM from scraped content

pub struct Intelligence;

impl Intelligence {
    pub fn build_context(&self, message: &str, business: &BusinessData) -> Context {
        // 1. Search scraped pages
        let relevant_pages = self.search_scraped_content(message, &business.scraped_pages);
        
        // 2. Extract relevant sections
        let context_text = self.extract_relevant_sections(relevant_pages);
        
        // 3. Build context object
        Context {
            scraped_content: context_text,
            business_name: business.business_name.clone(),
            website_url: business.website_url.clone(),
        }
    }
}
