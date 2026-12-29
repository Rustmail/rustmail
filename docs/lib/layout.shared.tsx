import type { BaseLayoutProps } from 'fumadocs-ui/layouts/shared';
import { appName, repositoryUrl } from './shared';

export function baseOptions(): BaseLayoutProps {
  return {
    nav: {
      title: (
        <>
          <img src="/static/logo.svg" alt="" width={24} height={22} />
          {appName}
        </>
      ),
    },
    githubUrl: repositoryUrl,
  };
}
