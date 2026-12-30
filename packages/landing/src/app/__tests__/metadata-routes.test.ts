import { readFileSync } from 'node:fs';
import type { MetadataRoute } from 'next';
import { describe, expect, it } from 'vitest';
import manifest from '../manifest';
import robots from '../robots';
import sitemap from '../sitemap';

describe('sitemap', () => {
  it('contains the canonical home and downloads routes exactly once', () => {
    const entries: MetadataRoute.Sitemap = sitemap();
    const urls = entries.map((entry) => entry.url);
    expect(urls).toEqual([
      'https://hieudoanm.github.io/open.prompter/',
      'https://hieudoanm.github.io/open.prompter/downloads/'
    ]);
    expect(entries[0]).toMatchObject({
      changeFrequency: 'weekly',
      priority: 1
    });
    expect(entries[1]).toMatchObject({
      changeFrequency: 'monthly',
      priority: 0.8
    });
  });
});

describe('robots', () => {
  it('welcomes search and AI crawlers and points to the sitemap', () => {
    const result = robots();
    expect(result.sitemap).toBe(
      'https://hieudoanm.github.io/open.prompter/sitemap.xml'
    );
    expect(result.rules).toEqual([
      { userAgent: '*', allow: '/' },
      {
        userAgent: [
          'GPTBot',
          'OAI-SearchBot',
          'ChatGPT-User',
          'ClaudeBot',
          'Claude-User',
          'PerplexityBot',
          'Google-Extended',
          'Applebot-Extended',
          'CCBot'
        ],
        allow: '/'
      }
    ]);
  });
});

describe('manifest', () => {
  it('describes the installable application with production scoped URLs', () => {
    const result = manifest();
    expect(result).toMatchObject({
      name: 'open.prompter — the native teleprompter',
      short_name: 'open.prompter',
      id: '/open.prompter/',
      start_url: '/open.prompter/',
      scope: '/open.prompter/',
      display: 'standalone'
    });
    expect(result.icons).toEqual(
      expect.arrayContaining([
        expect.objectContaining({ src: '/open.prompter/favicon.ico' }),
        expect.objectContaining({
          src: '/open.prompter/logo.svg',
          purpose: 'any'
        })
      ])
    );
  });
});

describe('GEO text files', () => {
  it('ships llms.txt with canonical links and direct facts', () => {
    const llms = readFileSync('public/llms.txt', 'utf8');
    expect(llms).toContain('# open.prompter');
    expect(llms).toContain('https://github.com/hieudoanm/open.prompter');
    expect(llms).toContain('https://hieudoanm.github.io/open.prompter/');
    expect(llms).toContain('teleprompter');
    expect(llms).toContain('MIT-licensed');
    expect(llms).toContain(
      '[Downloads](https://hieudoanm.github.io/open.prompter/downloads/)'
    );
  });

  it('ships a Markdown alternate for the home page', () => {
    const home = readFileSync('public/index.md', 'utf8');
    expect(home).toContain('# open.prompter');
    expect(home).toContain('## Features');
    expect(home).toContain('scripts/install.sh');
  });

  it('ships an expanded llms-full.txt with concise answers for AI systems', () => {
    const full = readFileSync('public/llms-full.txt', 'utf8');
    expect(full).toContain('## What it is');
    expect(full).toContain('### Downloads (/downloads/)');
    expect(full).toContain('teleprompter');
    expect(full).toContain('beam-splitter');
    expect(full).toContain('Install contract');
  });

  it('ships humans.txt attribution', () => {
    const humans = readFileSync('public/humans.txt', 'utf8');
    expect(humans).toContain('Name: open.prompter');
    expect(humans).toContain('https://github.com/hieudoanm');
  });
});
