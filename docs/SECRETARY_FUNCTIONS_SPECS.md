# SECRETARY FUNCTIONS SPECIFICATIONS

**Version:** 1.0
**Created:** 2025-11-22

---

## OVERVIEW

Local file operations and processing capabilities - the "low-hanging fruit" that secretaries actually do.

**Philosophy:** Most operations are FREE (local processing). API costs only when Tia needs to understand content or generate new designs.

---

## FILE AUTO-SORTING

### Feature

**What It Does:**
- Tia reads files in output folder
- Understands content via file inspection (and Claude Vision if needed)
- Sorts into project directories
- Remembers context for later

### Implementation

**Frontend:**
```javascript
// User drops file into output folder
// Desktop app watches folder for changes

function watchOutputFolder(folderPath) {
  const watcher = chokidar.watch(folderPath, {
    persistent: true,
    ignoreInitial: true
  });

  watcher.on('add', async (filePath) => {
    // New file detected
    await processAndSortFile(filePath);
  });
}

async function processAndSortFile(filePath) {
  // Step 1: Get file metadata
  const stats = fs.statSync(filePath);
  const fileName = path.basename(filePath);
  const fileType = path.extname(filePath);

  // Step 2: Determine content (light inspection first)
  let category = await determineCategory(filePath, fileName, fileType);

  // Step 3: Move to appropriate directory
  const targetDir = getProjectDirectory(category);
  const newPath = path.join(targetDir, fileName);
  fs.renameSync(filePath, newPath);

  // Step 4: Update KIP metadata
  await kipWasmActor.add_file_metadata(userPrincipal, {
    file_name: fileName,
    file_path: newPath,
    file_type: fileType,
    category: category,
    sorted_at: Date.now()
  });

  console.log(`Sorted ${fileName} → ${targetDir}`);
}

async function determineCategory(filePath, fileName, fileType) {
  // Light inspection (free)
  if (fileName.includes('invoice')) return 'invoices';
  if (fileName.includes('receipt')) return 'receipts';
  if (fileType === '.py') return 'code';
  if (fileType === '.pdf') return 'documents';

  // If unclear, ask Tia (uses Claude Vision - costs tokens)
  const content = await readFilePreview(filePath);
  const category = await askTiaToCategor ize(content);
  return category;
}
```

**Backend (if Vision needed):**
```python
@app.post('/categorize-file')
async def categorize_file(file: UploadFile, principal: str):
    # Read file
    content = await file.read()

    # Use Claude Vision to understand file
    response = anthropic.messages.create(
        model="claude-sonnet-4-20250514",
        max_tokens=100,
        messages=[{
            "role": "user",
            "content": [
                {
                    "type": "image",
                    "source": {
                        "type": "base64",
                        "media_type": file.content_type,
                        "data": base64.b64encode(content).decode()
                    }
                },
                {
                    "type": "text",
                    "text": "What category does this file belong to? Reply with one word: invoice, receipt, code, document, design, or other."
                }
            ]
        }]
    )

    category = response.content[0].text.strip().lower()

    return {"category": category}
```

---

## VECTOR GENERATION (Image → SVG/DXF)

### Feature

**What It Does:**
- Converts raster images (PNG, JPG) to vector files (SVG, DXF)
- For laser cutters (Lightburn), engravers, CNC machines
- Clean paths, proper scaling

### Implementation

**Using Potrace (FREE):**
```python
# Backend: /vectorize endpoint
import potrace
from PIL import Image

@app.post('/vectorize')
async def vectorize_image(file: UploadFile, output_format: str = 'svg'):
    # Read image
    image_data = await file.read()
    image = Image.open(io.BytesIO(image_data))

    # Convert to grayscale
    image = image.convert('L')

    # Convert to bitmap (black and white)
    threshold = 128
    image_bw = image.point(lambda x: 0 if x < threshold else 255, '1')

    # Trace with Potrace
    bitmap = potrace.Bitmap(np.array(image_bw))
    path = bitmap.trace()

    # Generate output
    if output_format == 'svg':
        svg_output = f'<svg xmlns="http://www.w3.org/2000/svg" width="{image.width}" height="{image.height}">'
        svg_output += path.to_svg()
        svg_output += '</svg>'

        output_file = f"/tmp/{uuid.uuid4()}.svg"
        with open(output_file, 'w') as f:
            f.write(svg_output)

    elif output_format == 'dxf':
        # Convert to DXF for CAD software
        dxf_output = path.to_dxf()

        output_file = f"/tmp/{uuid.uuid4()}.dxf"
        with open(output_file, 'w') as f:
            f.write(dxf_output)

    # Upload to user's output folder
    final_url = upload_to_user_storage(output_file, principal)

    return {
        "vector_url": final_url,
        "format": output_format,
        "cost_tokens": 0.02  # Minimal cost for processing
    }
```

**Frontend:**
```javascript
async function convertToVector(file, format = 'svg') {
  const formData = new FormData();
  formData.append('file', file);
  formData.append('output_format', format);
  formData.append('principal', userPrincipal);

  const response = await fetch('https://138.197.211.87:5000/vectorize', {
    method: 'POST',
    body: formData
  });

  const { vector_url } = await response.json();

  // Download to output folder
  downloadFile(vector_url, `${file.name}.${format}`);

  showSuccess(`Vector file created: ${file.name}.${format}`);
}
```

---

## IMAGE SPLITTING (Large Format Printing)

### Feature

**What It Does:**
- Takes large image
- Splits into tiles (e.g., 3x3 grid)
- For printing murals, large posters
- Small pieces that make the whole

### Implementation

**Using PIL/Pillow (FREE):**
```python
# Backend: /split-image endpoint
from PIL import Image

@app.post('/split-image')
async def split_image(file: UploadFile, grid_size: str = '3x3'):
    # Parse grid size
    cols, rows = map(int, grid_size.split('x'))

    # Read image
    image_data = await file.read()
    image = Image.open(io.BytesIO(image_data))

    # Calculate tile dimensions
    width, height = image.size
    tile_width = width // cols
    tile_height = height // rows

    # Split into tiles
    tiles = []
    for row in range(rows):
        for col in range(cols):
            left = col * tile_width
            upper = row * tile_height
            right = left + tile_width
            lower = upper + tile_height

            tile = image.crop((left, upper, right, lower))

            # Save tile
            tile_filename = f"tile_{row+1}_{col+1}.png"
            tile_path = f"/tmp/{tile_filename}"
            tile.save(tile_path)

            # Upload to user storage
            tile_url = upload_to_user_storage(tile_path, principal)
            tiles.append({
                "position": f"{row+1},{col+1}",
                "url": tile_url
            })

    return {
        "tiles": tiles,
        "grid_size": grid_size,
        "total_tiles": len(tiles)
    }
```

**Frontend:**
```javascript
async function splitForPrinting(file, gridSize = '3x3') {
  const formData = new FormData();
  formData.append('file', file);
  formData.append('grid_size', gridSize);
  formData.append('principal', userPrincipal);

  const response = await fetch('https://138.197.211.87:5000/split-image', {
    method: 'POST',
    body: formData
  });

  const { tiles } = await response.json();

  // Download all tiles
  tiles.forEach(tile => {
    downloadFile(tile.url, `tile_${tile.position}.png`);
  });

  showSuccess(`Image split into ${tiles.length} tiles`);
}
```

---

## PDF OPERATIONS

### Features

**PDF Merge:**
- Combine multiple PDFs into one
- Useful for: contracts, proposals, documentation packets

**PDF Split:**
- Extract specific pages from PDF
- Create separate files per page

**Page Extraction:**
- Extract pages 5-10 from large PDF

### Implementation

**Using PyPDF2/pikepdf (FREE):**
```python
# Backend: PDF operations
from pypdf import PdfReader, PdfWriter

@app.post('/pdf/merge')
async def merge_pdfs(files: List[UploadFile], principal: str):
    writer = PdfWriter()

    # Add all pages from all PDFs
    for file in files:
        content = await file.read()
        reader = PdfReader(io.BytesIO(content))

        for page in reader.pages:
            writer.add_page(page)

    # Save merged PDF
    output_path = f"/tmp/merged_{uuid.uuid4()}.pdf"
    with open(output_path, 'wb') as output_file:
        writer.write(output_file)

    # Upload to user storage
    final_url = upload_to_user_storage(output_path, principal)

    return {"merged_url": final_url}

@app.post('/pdf/split')
async def split_pdf(file: UploadFile, pages: str, principal: str):
    # Parse page range (e.g., "1-5" or "3,7,9-12")
    page_ranges = parse_page_ranges(pages)

    content = await file.read()
    reader = PdfReader(io.BytesIO(content))

    writer = PdfWriter()

    for page_num in page_ranges:
        if 0 <= page_num < len(reader.pages):
            writer.add_page(reader.pages[page_num])

    # Save extracted pages
    output_path = f"/tmp/extracted_{uuid.uuid4()}.pdf"
    with open(output_path, 'wb') as output_file:
        writer.write(output_file)

    final_url = upload_to_user_storage(output_path, principal)

    return {"extracted_url": final_url}
```

**Frontend:**
```javascript
async function mergePDFs(files) {
  const formData = new FormData();
  files.forEach(file => formData.append('files', file));
  formData.append('principal', userPrincipal);

  const response = await fetch('https://138.197.211.87:5000/pdf/merge', {
    method: 'POST',
    body: formData
  });

  const { merged_url } = await response.json();
  downloadFile(merged_url, 'merged.pdf');
}

async function extractPages(pdfFile, pageRange) {
  const formData = new FormData();
  formData.append('file', pdfFile);
  formData.append('pages', pageRange);  // e.g., "1-5,10-15"
  formData.append('principal', userPrincipal);

  const response = await fetch('https://138.197.211.87:5000/pdf/split', {
    method: 'POST',
    body: formData
  });

  const { extracted_url } = await response.json();
  downloadFile(extracted_url, 'extracted.pdf');
}
```

---

## OCR (Optical Character Recognition)

### Feature

**What It Does:**
- Extract text from images
- Convert scanned documents to searchable text
- Process receipts, invoices, screenshots

### Implementation

**Using Tesseract (FREE):**
```python
# Backend: /ocr endpoint
import pytesseract
from PIL import Image

@app.post('/ocr')
async def extract_text_from_image(file: UploadFile, language: str = 'eng'):
    # Read image
    image_data = await file.read()
    image = Image.open(io.BytesIO(image_data))

    # Perform OCR
    text = pytesseract.image_to_string(image, lang=language)

    return {
        "text": text,
        "language": language,
        "char_count": len(text)
    }
```

**Frontend:**
```javascript
async function extractTextFromImage(file) {
  const formData = new FormData();
  formData.append('file', file);
  formData.append('language', 'eng');

  const response = await fetch('https://138.197.211.87:5000/ocr', {
    method: 'POST',
    body: formData
  });

  const { text } = await response.json();

  // Show extracted text to user
  showModal({
    title: "Extracted Text",
    content: text,
    actions: [
      { label: "Copy", onClick: () => navigator.clipboard.writeText(text) },
      { label: "Save as TXT", onClick: () => saveAsFile(text, 'extracted.txt') }
    ]
  });
}
```

---

## FORMAT CONVERSION

### Image Formats

**Supported conversions:**
- PNG ↔ JPG
- PNG → WebP
- SVG → PNG
- HEIC → JPG (for iPhone photos)

**Implementation:**
```python
# Backend: /convert/image endpoint
from PIL import Image

@app.post('/convert/image')
async def convert_image_format(file: UploadFile, target_format: str):
    # Read image
    image_data = await file.read()
    image = Image.open(io.BytesIO(image_data))

    # Convert
    if target_format.lower() == 'jpg' and image.mode == 'RGBA':
        # Remove alpha channel for JPG
        rgb_image = Image.new('RGB', image.size, (255, 255, 255))
        rgb_image.paste(image, mask=image.split()[3])
        image = rgb_image

    # Save in new format
    output_path = f"/tmp/converted_{uuid.uuid4()}.{target_format}"
    image.save(output_path, format=target_format.upper())

    # Upload
    final_url = upload_to_user_storage(output_path, principal)

    return {"converted_url": final_url}
```

### Document Formats

**Supported:**
- DOCX → PDF
- TXT → PDF
- Markdown → PDF

**Using libraries:**
- `python-docx` for DOCX
- `reportlab` for PDF generation
- `markdown2` for Markdown parsing

---

## FILE RENAMING (Smart)

### Feature

**What It Does:**
- Intelligently rename files based on content
- Add timestamps, project names, categories
- Batch renaming with patterns

**Example:**
- `IMG_1234.jpg` → `2025-11-22_Lightburn_Design.jpg`
- `Document.pdf` → `Invoice_Zotiak_Nov2025.pdf`

**Implementation:**
```python
@app.post('/rename-smart')
async def smart_rename(file_path: str, principal: str):
    # Read file content
    content = get_file_preview(file_path)

    # Ask Claude to suggest name
    response = anthropic.messages.create(
        model="claude-sonnet-4-20250514",
        max_tokens=50,
        messages=[{
            "role": "user",
            "content": f"Suggest a descriptive filename for this file. Current name: {os.path.basename(file_path)}. Content preview: {content[:200]}. Reply with just the filename, no explanation."
        }]
    )

    suggested_name = response.content[0].text.strip()

    # Rename file
    new_path = os.path.join(os.path.dirname(file_path), suggested_name)
    os.rename(file_path, new_path)

    # Update KIP metadata
    await update_file_metadata(principal, file_path, new_path)

    return {"new_name": suggested_name}
```

---

## COST SUMMARY

**FREE Operations (Local Processing):**
- Image → Vector (Potrace)
- PDF merge/split (PyPDF2)
- Image splitting (PIL)
- OCR (Tesseract)
- Format conversion (PIL, python-docx)
- File sorting (basic pattern matching)

**API Cost Operations:**
- File categorization (Claude Vision) - Only if pattern matching fails
- Smart renaming (Claude text) - Only if user requests
- Image understanding (Claude Vision) - Only when necessary

---

## UI INTEGRATION

### Secretary Functions Menu

```javascript
function SecretaryMenu() {
  return (
    <div className="p-4 bg-white rounded shadow">
      <h3 className="font-bold mb-4">📎 Secretary Functions</h3>

      <button onClick={openVectorizer}>Image → Vector (SVG/DXF)</button>
      <button onClick={openImageSplitter}>Split Image for Printing</button>
      <button onClick={openPDFMerger}>Merge PDFs</button>
      <button onClick={openPDFSplitter}>Split/Extract PDF Pages</button>
      <button onClick={openOCR}>Extract Text (OCR)</button>
      <button onClick={openFormatConverter}>Convert File Format</button>
      <button onClick={enableAutoSort}>Enable Auto-Sort Files</button>
    </div>
  );
}
```

---

## NEXT STEPS

1. Install Python dependencies (Potrace, PIL, PyPDF2, Tesseract)
2. Test each function locally
3. Build UI for secretary functions
4. Integrate with file tab
5. Add to desktop app (local file watching)
6. Test end-to-end workflows

---

*Secretary functions ready to make Tia incredibly useful!*
