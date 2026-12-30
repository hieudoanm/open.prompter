import type { Metadata, NextPage } from 'next';
import {
  PiArrowsHorizontal,
  PiGauge,
  PiKeyboard,
  PiMonitor,
  PiShieldCheck,
  PiTextAa
} from 'react-icons/pi';
import CTA from '@/components/molecules/CTA';
import Features, { type Feature } from '@/components/molecules/Features';
import Hero from '@/components/molecules/Hero';
import SectionHead from '@/components/molecules/SectionHead';
import Terminal from '@/components/molecules/Terminal';
import PrompterDemo from '@/components/demo/PrompterDemo';

export const metadata: Metadata = {
  alternates: {
    canonical: '/',
    types: {
      'text/markdown': [
        { url: '/index.md', title: 'open.prompter overview in Markdown' }
      ]
    }
  }
};

const GITHUB = 'https://github.com/hieudoanm/open.prompter';

const FEATURES: Feature[] = [
  {
    icon: PiGauge,
    title: 'Steady, drift-free scrolling',
    body: 'Scroll position is derived from wall-clock time, never accumulated per frame — a dropped frame cannot slow or jitter the scroll.'
  },
  {
    icon: PiArrowsHorizontal,
    title: 'Mirror modes for real rigs',
    body: 'Horizontal flip for beam-splitter glass, vertical flip for ceiling mounts. It is a rendering transform — the script itself never changes.'
  },
  {
    icon: PiKeyboard,
    title: 'Keyboard-first control',
    body: 'Space plays and pauses, arrows adjust speed and seek. Tune the pace live without breaking eye contact with the lens.'
  },
  {
    icon: PiTextAa,
    title: 'Type that reads at distance',
    body: 'Large light-on-black text by default, with font size, margins and high-contrast themes adjustable mid-scroll.'
  },
  {
    icon: PiMonitor,
    title: 'One small native binary',
    body: 'Built with Rune — no Electron, no runtime to install. macOS, Linux and Windows ship from the same crate.'
  },
  {
    icon: PiShieldCheck,
    title: 'No accounts, no cloud',
    body: 'Scripts are local files. Nothing is uploaded, synced or tracked — the prompter never touches the network.'
  }
];

const INSTALL_LINES = [
  '# install the latest release — one line',
  '$ curl -fsSL https://raw.githubusercontent.com/hieudoanm/open.prompter/master/scripts/install.sh | bash',
  '',
  '# audit first: the script is plain bash in the repo',
  '$ curl -fsSL https://raw.githubusercontent.com/hieudoanm/open.prompter/master/scripts/install.sh | less'
];

const FAQS = [
  {
    q: 'What is open.prompter?',
    a: 'A native teleprompter desktop app: you load a plain-text or Markdown script, press play, and the text scrolls upward at a steady, adjustable pace — the same text you would read off hardware teleprompter glass.'
  },
  {
    q: 'Does it work with a beam-splitter rig?',
    a: 'Yes. A horizontal mirror flip renders the text backwards so the glass reflection reads correctly, and a vertical flip covers ceiling-mount setups. Mirroring is a display transform — your script file is never modified.'
  },
  {
    q: 'Which platforms are supported?',
    a: 'macOS (Apple Silicon and Intel), Linux (x86_64) and Windows (x64 and ARM64). Each is a single small native binary built from the same Rust crate — no Electron and nothing else to install.'
  },
  {
    q: 'Does it need an account or internet access?',
    a: 'No. Scripts are local files and the app makes no network calls. There is no sign-up, no sync service and no telemetry.'
  },
  {
    q: 'Is it free?',
    a: 'Yes — MIT-licensed open source. The full source, the install scripts and the build pipelines are in the GitHub repository.'
  }
];

const FAQ_JSON_LD = {
  '@context': 'https://schema.org',
  '@type': 'FAQPage',
  mainEntity: FAQS.map((faq) => ({
    '@type': 'Question',
    name: faq.q,
    acceptedAnswer: { '@type': 'Answer', text: faq.a }
  }))
};

const HomePage: NextPage = () => {
  return (
    <>
      <script
        type="application/ld+json"
        dangerouslySetInnerHTML={{ __html: JSON.stringify(FAQ_JSON_LD) }}
      />
      <Hero
        title={
          <>
            Read the script,{' '}
            <span className="text-primary">not your memory</span>
          </>
        }
        description="open.prompter is a native teleprompter for macOS, Linux and Windows — load a script, press play, and the text scrolls at a steady, controlled pace."
        primary={{ label: 'Download', href: '/downloads/' }}
        secondary={{ label: 'View on GitHub', href: GITHUB, external: true }}
        stats={[
          { value: '3', label: 'desktop platforms' },
          { value: '1', label: 'small binary' },
          { value: '0', label: 'network calls' }
        ]}
      >
        <PrompterDemo />
      </Hero>
      <section id="install" className="mx-auto w-full max-w-3xl px-4 pb-4">
        <Terminal lines={INSTALL_LINES} />
      </section>
      <Features
        title="What’s inside"
        description="The text half of the rig — nothing more, nothing less."
        features={FEATURES}
      />
      <section className="mx-auto w-full max-w-5xl px-4 py-16">
        <SectionHead
          title="Answers in plain language"
          description="The questions everyone asks before the first recording."
        />
        <div className="mt-8 space-y-6">
          {FAQS.map((faq) => (
            <div key={faq.q} className="border-base-300 border-b pb-6">
              <h3 className="text-base-content text-lg font-semibold">
                {faq.q}
              </h3>
              <p className="text-base-content/70 mt-2 leading-relaxed">
                {faq.a}
              </p>
            </div>
          ))}
        </div>
      </section>
      <CTA
        title="Roll it"
        description="Install the binary, open your script, hit record."
        primary={{ label: 'Browse downloads', href: '/downloads/' }}
        secondary={{ label: 'View on GitHub', href: GITHUB, external: true }}
      />
    </>
  );
};

export default HomePage;
