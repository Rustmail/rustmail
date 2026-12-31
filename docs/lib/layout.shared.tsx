import type { BaseLayoutProps } from 'fumadocs-ui/layouts/shared';
import { appName, repositoryUrl, websiteUrl } from './shared';

export function baseOptions(): BaseLayoutProps {
  return {
    nav: {
      title: (
        <>
          <img src="/static/logo-mark.webp" alt="" width={24} height={24} />
          {appName}
        </>
      ),
    },
    links: [{ text: 'Website', url: websiteUrl, external: true }],
    githubUrl: repositoryUrl,
  };
}
