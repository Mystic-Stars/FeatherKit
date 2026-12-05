# FeatherKit Tool names, descriptions, and per-tool strings (en-US)

# Converters
tool-json-yaml = JSON ↔ YAML
    .desc = Convert between JSON and YAML while preserving key order.
tool-timestamp = Timestamp Converter
    .desc = Convert Unix timestamps and human-readable dates across time zones.
tool-number-base = Number Base Converter
    .desc = Convert arbitrary-precision numbers between BIN, OCT, DEC, and HEX.
tool-cron = Cron Parser
    .desc = Parse cron expressions and preview upcoming execution times.

# Encoders / Decoders
tool-base64-text = Base64 Text
    .desc = Encode and decode UTF-8 text or inspect binary Base64 payloads.
tool-base64-image = Base64 Image
    .desc = Convert image files to Base64 data URIs and preview decoded images.
tool-url = URL Encoder / Decoder
    .desc = Percent-encode or decode URLs and inspect query parameters.
tool-html = HTML Entities
    .desc = Encode or decode HTML special characters and numeric entities.
tool-gzip = GZip Compressor
    .desc = Compress text to Base64 GZip or decompress GZip payloads.
tool-jwt = JWT Debugger
    .desc = Decode, verify HS256/384/512 signatures, and encode JSON Web Tokens.
tool-qr = QR Code Generator
    .desc = Generate crisp QR codes with configurable error correction and PNG export.
tool-escape = String Escape / Unescape
    .desc = Escape or unescape strings for JSON, C/JS, Unicode, and SQL.

# Formatters
tool-json-formatter = JSON Formatter
    .desc = Format, minify, validate, and browse JSON documents as a tree.
tool-sql-formatter = SQL Formatter
    .desc = Format SQL queries with customizable indentation and keyword casing.
tool-xml-formatter = XML Formatter
    .desc = Pretty-print or minify XML documents while preserving comments and CDATA.

# Generators
tool-hash = Hash / Checksum
    .desc = Compute MD5, SHA-1/2/3, CRC32, and HMAC digests for text or files.
tool-uuid = UUID / ULID Generator
    .desc = Generate UUID v4/v7, ULID, or Nil IDs and inspect existing UUIDs.
tool-lorem = Lorem Ipsum
    .desc = Generate Latin or Chinese placeholder words, sentences, and paragraphs.
tool-password = Password Generator
    .desc = Generate cryptographically strong passwords with entropy estimation.

# Graphics
tool-color = Color Converter
    .desc = Pick colors, convert between HEX/RGB/HSL/HSV/CMYK, and check WCAG contrast.

# Testers
tool-regex = Regex Tester
    .desc = Test regular expressions with live highlights, capture groups, and replacement.
tool-json-path = JSONPath Tester
    .desc = Query JSON documents with RFC 9535 JSONPath expressions.

# Text
tool-text-utils = Text Utilities
    .desc = Transform text case, manipulate lines, and view live text statistics.
tool-text-diff = Text Diff
    .desc = Compare two texts with line, word, or character diff highlighting.
tool-list-compare = List Compare
    .desc = Find unique items, intersections, and unions between two line lists.
tool-markdown = Markdown Preview
    .desc = Write Markdown and preview rendered blocks natively.

# Base64 Text
base64-mode = Conversion Mode
base64-url-safe = URL-Safe Alphabet
base64-url-safe-desc = Use '-' and '_' instead of '+' and '/'.
base64-no-pad = Omit Padding
base64-no-pad-desc = Do not append trailing '=' padding characters.
base64-binary-notice = Decoded payload ({ $bytes } bytes) is not valid UTF-8. Showing hexadecimal preview below.
