import { render, screen } from '@testing-library/react';
import { describe, expect, it } from 'vitest';
import PrompterDemo from '../PrompterDemo';

describe('PrompterDemo', () => {
  it('renders the scrolling script with an accessible label', () => {
    render(<PrompterDemo />);
    expect(
      screen.getByRole('img', { name: /teleprompter preview/i })
    ).toBeInTheDocument();
  });

  it('duplicates the script lines for a seamless loop', () => {
    const { container } = render(<PrompterDemo />);
    const lines = container.querySelectorAll('.prompter-scroll p');
    // 15 script lines rendered twice
    expect(lines.length).toBe(30);
  });

  it('shows the playing state and reading line', () => {
    const { container } = render(<PrompterDemo />);
    expect(container.textContent).toContain('playing');
    expect(container.querySelector('.prompter-scroll')).not.toBeNull();
  });
});
