import type { Metadata } from 'next';
import {
  PiAppleLogo,
  PiDesktop,
  PiLinuxLogo,
  PiTerminal,
  PiWindowsLogo
} from 'react-icons/pi';
import DownloadsTemplate, {
  type DownloadCell
} from '@/components/templates/DownloadsTemplate';

export const metadata: Metadata = {
  title: 'Downloads',
  description:
    'Download open.prompter — the native teleprompter — for macOS, Linux and Windows, or install it with the one-line script.',
  alternates: { canonical: '/downloads/' }
};

const RELEASE = 'https://github.com/hieudoanm/open.prompter/releases/latest';
const asset = (triple: string, exe = ''): string =>
  `https://github.com/hieudoanm/open.prompter/releases/latest/download/open-prompter-${triple}${exe}`;

const CELLS: DownloadCell[] = [
  {
    name: 'macOS (Apple Silicon)',
    icon: PiAppleLogo,
    desc: 'Native binary for Apple Silicon Macs. Unsigned — right-click → Open on first run.',
    assets: [
      { label: 'aarch64 binary', href: asset('aarch64-apple-darwin') },
      { label: 'sha256', href: `${asset('aarch64-apple-darwin')}.sha256` }
    ]
  },
  {
    name: 'macOS (Intel)',
    icon: PiAppleLogo,
    desc: 'Native binary for Intel Macs. Unsigned — right-click → Open on first run.',
    assets: [
      { label: 'x86_64 binary', href: asset('x86_64-apple-darwin') },
      { label: 'sha256', href: `${asset('x86_64-apple-darwin')}.sha256` }
    ]
  },
  {
    name: 'Linux',
    icon: PiLinuxLogo,
    desc: 'x86_64 binary, statically linked enough for any modern distribution.',
    assets: [
      { label: 'x86_64 binary', href: asset('x86_64-unknown-linux-gnu') },
      { label: 'sha256', href: `${asset('x86_64-unknown-linux-gnu')}.sha256` }
    ]
  },
  {
    name: 'Windows (x64)',
    icon: PiWindowsLogo,
    desc: 'Native x86_64 executable. Unsigned — expect a SmartScreen prompt on first run.',
    assets: [
      { label: 'x86_64 exe', href: asset('x86_64-pc-windows-msvc', '.exe') },
      {
        label: 'sha256',
        href: `${asset('x86_64-pc-windows-msvc', '.exe')}.sha256`
      }
    ]
  },
  {
    name: 'Windows (ARM64)',
    icon: PiWindowsLogo,
    desc: 'Native ARM64 executable for Snapdragon and other ARM Windows devices.',
    assets: [
      { label: 'ARM64 exe', href: asset('aarch64-pc-windows-msvc', '.exe') },
      {
        label: 'sha256',
        href: `${asset('aarch64-pc-windows-msvc', '.exe')}.sha256`
      }
    ]
  }
];

const DownloadsPage = () => {
  return (
    <DownloadsTemplate
      main={false}
      title="Downloads"
      tagline="Binaries are attached to the rolling latest release. Verify the sha256 after downloading."
      releaseUrl={RELEASE}
      sections={[
        {
          icon: PiDesktop,
          title: 'Desktop binaries',
          cells: CELLS,
          dropdown: true,
          cols: 'sm:grid-cols-3',
          note: (
            <div className="bg-base-200 mt-6 rounded-2xl p-6">
              <h3 className="text-base-content m-0 mb-2 flex items-center gap-2 text-lg">
                <PiTerminal className="h-5 w-5" />
                One-line install
              </h3>
              <p className="text-base-content/60 mb-4 text-sm">
                The install script detects your platform, downloads the right
                binary, verifies the checksum and installs to{' '}
                <code className="font-mono text-xs">~/.local/bin</code>:
              </p>
              <pre className="bg-neutral text-neutral-content overflow-x-auto rounded-lg px-4 py-3 font-mono text-sm">
                {`curl -fsSL https://raw.githubusercontent.com/hieudoanm/open.prompter/master/scripts/install.sh | bash`}
              </pre>
              <p className="text-base-content/50 mt-4 text-sm">
                Prefer to build it yourself?{' '}
                <code className="font-mono text-xs">
                  git clone https://github.com/hieudoanm/open.prompter && cd
                  open.prompter/packages/apps/cross/rune && cargo build
                  --release
                </code>
              </p>
            </div>
          )
        }
      ]}
    />
  );
};

export default DownloadsPage;
