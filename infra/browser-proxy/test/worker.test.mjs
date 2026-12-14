import { test } from 'node:test';
import assert from 'node:assert/strict';

import { isPublicUrl, prepareHtml, rewriteLinks } from '../src/index.js';

test('public pages are allowed', () => {
  for (const url of [
    'https://en.wikipedia.org/wiki/Internet_Computer',
    'http://example.com/a?b=1',
    'https://news.ycombinator.com',
  ]) {
    assert.equal(isPublicUrl(url), true, url);
  }
});

test('the relay cannot be turned inward', () => {
  for (const url of [
    'http://localhost:8080/admin',
    'http://127.0.0.1/',
    'http://169.254.169.254/latest/meta-data/',
    'http://10.0.0.5/',
    'http://172.16.4.2/',
    'http://192.168.1.1/',
    'http://[::1]/',
    'http://metadata.google.internal/computeMetadata/v1/',
    'file:///etc/passwd',
    'ftp://example.com/file',
    'javascript:alert(1)',
    'https://user:pass@example.com/',
    'not a url',
  ]) {
    assert.equal(isPublicUrl(url), false, url);
  }
});

test('a page gets a base so its images and links resolve', () => {
  const html = '<html><head><title>t</title></head><body><img src="/a.png"></body></html>';
  const out = prepareHtml(html, 'https://example.com/x/y');
  assert.match(out, /<head><base href="https:\/\/example\.com\/x\/y">/);
});

test('a base that already exists is left alone', () => {
  const html = '<html><head><base href="https://cdn.example.com/"></head></html>';
  assert.equal(prepareHtml(html, 'https://example.com/'), html);
});

test('links stay inside the relay', () => {
  const html = '<a class="x" href="/wiki/ICP">a</a> <a href="mailto:a@b.c">m</a> <a href="#top">t</a>';
  const out = rewriteLinks(html, 'https://en.wikipedia.org/wiki/X');
  assert.match(out, /href="\/\?url=https%3A%2F%2Fen\.wikipedia\.org%2Fwiki%2FICP"/);
  assert.match(out, /href="mailto:a@b\.c"/);
  assert.match(out, /href="#top"/);
});
