import { render, screen } from '@testing-library/react';
import { describe, expect, it } from 'vitest';
import HomePage, { metadata } from '../page';

describe('HomePage', () => {
  it('renders the hero, features, FAQ and CTA sections', () => {
    render(<HomePage />);

    expect(
      screen.getByRole('heading', {
        level: 1,
        name: /read the script, not your memory/i
      })
    ).toBeInTheDocument();
    expect(
      screen.getByRole('heading', { name: /what’s inside/i })
    ).toBeInTheDocument();
    expect(
      screen.getByRole('heading', { name: /answers in plain language/i })
    ).toBeInTheDocument();
    expect(
      screen.getByRole('heading', { name: /roll it/i })
    ).toBeInTheDocument();
  });

  it('shows the real install one-liner in the terminal', () => {
    const { container } = render(<HomePage />);
    expect(container.textContent).toContain(
      'curl -fsSL https://raw.githubusercontent.com/hieudoanm/open.prompter/master/scripts/install.sh | bash'
    );
  });

  it('links to GitHub and the downloads page', () => {
    render(<HomePage />);
    expect(
      screen.getAllByRole('link', { name: /download/i })[0]
    ).toHaveAttribute('href', '/downloads');
    expect(
      screen.getAllByRole('link', { name: /view on github/i })[0]
    ).toHaveAttribute('href', 'https://github.com/hieudoanm/open.prompter');
  });

  it('renders the teleprompter feature copy', () => {
    const { container } = render(<HomePage />);
    expect(container.textContent).toContain('Steady, drift-free scrolling');
    expect(container.textContent).toContain('Mirror modes for real rigs');
    expect(container.textContent).toContain('No accounts, no cloud');
  });

  it('renders citation-friendly FAQ content and FAQ structured data', () => {
    const { container } = render(<HomePage />);
    expect(container.textContent).toContain('What is open.prompter?');
    expect(container.textContent).toContain(
      'Does it work with a beam-splitter rig?'
    );
    expect(container.textContent).toContain('Is it free?');

    const scripts = container.querySelectorAll(
      'script[type="application/ld+json"]'
    );
    const faqScript = Array.from(scripts).find((node) =>
      node.textContent?.includes('FAQPage')
    );
    expect(faqScript).toBeTruthy();
    const json = JSON.parse(faqScript?.textContent ?? '{}');
    expect(json['@type']).toBe('FAQPage');
    expect(json.mainEntity).toHaveLength(5);
    expect(json.mainEntity[0].name).toBe('What is open.prompter?');
  });

  it('exports canonical metadata for the home page', () => {
    expect(metadata.alternates?.canonical).toBe('/');
    const types = metadata.alternates?.types as Record<
      string,
      { url: string }[]
    >;
    expect(types['text/markdown'][0].url).toBe('/index.md');
  });
});
