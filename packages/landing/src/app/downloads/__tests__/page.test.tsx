import { renderToStaticMarkup } from 'react-dom/server';
import { describe, expect, it } from 'vitest';
import Downloads, { metadata } from '../page';

const html = renderToStaticMarkup(<Downloads />);

describe('downloads page', () => {
  it('exports downloads metadata', () => {
    expect(metadata.title).toBe('Downloads');
    expect(metadata.description).toContain('teleprompter');
  });

  it('renders all platform cards with per-arch variants in their dropdowns', () => {
    for (const text of ['macOS', 'Linux', 'Windows']) {
      expect(html).toContain(text);
    }
    for (const variant of ['Apple Silicon', 'Intel', 'ARM64']) {
      expect(html).toContain(variant);
    }
  });

  it('links to the real release artifact names', () => {
    for (const triple of [
      'aarch64-apple-darwin',
      'x86_64-apple-darwin',
      'x86_64-unknown-linux-gnu',
      'x86_64-pc-windows-msvc',
      'aarch64-pc-windows-msvc'
    ]) {
      expect(html).toContain(`open-prompter-${triple}`);
    }
    expect(html).toContain('releases/latest/download/');
  });

  it('offers checksums and the one-line install', () => {
    expect(html).toContain('.sha256');
    expect(html).toContain('scripts/install.sh | bash');
  });

  it('discloses the unsigned-binary first-run prompts honestly', () => {
    expect(html).toContain('right-click');
    expect(html).toContain('SmartScreen');
  });
});
