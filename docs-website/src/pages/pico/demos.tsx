import Head from '@docusaurus/Head';
import useBaseUrl from '@docusaurus/useBaseUrl';
import Layout from '@theme/Layout';
import styles from '../../css/pico-demos.module.css';

const demos = [
  {
    title: 'Traffic control',
    slug: 'traffic/',
    image: 'traffic',
    description:
      'Close a bridge in Königsberg and watch drivers find another way across the river. Switch libraries to compare frame rates.',
  },
  {
    title: 'Hot Potato Relay',
    slug: 'successors/',
    image: 'successors',
    description:
      'Everyone passes the potato to one person. Change who passes to whom and see how quickly each library finds who holds it after a given number of passes.',
  },
  {
    title: 'The repository weigh-in',
    slug: 'directory-sizes/',
    image: 'directory-sizes',
    description:
      'Put a Git repository on the scale. Replay real commits and see how quickly each library updates folder sizes as files grow, shrink, or move.',
  },
  {
    title: 'Premier League standings',
    slug: 'standings/',
    image: 'standings',
    description:
      'Feed a season’s scores into the results teleprinter, one match at a time. Each library updates the clubs’ records and ranks the league again.',
  },
  {
    title: 'Pico Explorer',
    slug: '',
    image: 'explorer',
    description:
      'Edit a source, batch writes, or retain a computation. Follow the changes through a live Pico dependency graph.',
  },
];

export default function PicoDemos(): JSX.Element {
  const shareImage = useBaseUrl('/img/pico-demos/social.jpg', {
    absolute: true,
  });
  return (
    <Layout
      title="Pico demos"
      description="Try four interactive signals benchmarks and explore a live Pico dependency graph."
    >
      <Head>
        <meta property="og:image" content={shareImage} />
        <meta name="twitter:image" content={shareImage} />
      </Head>
      <main className={styles.page}>
        <h1>Pico demos</h1>
        <p className={styles.intro}>
          Run the same workload with different signals libraries on your device,
          or open Pico Explorer to see how a dependency graph updates. Read the{' '}
          <a href="/blog/2026/12/03/building-the-worlds-fastest-signals-library/">
            Pico announcement
          </a>
          .
        </p>
        <div className={styles.grid}>
          {demos.map(({ title, slug, image, description }) => (
            <a
              key={title}
              className={styles.card}
              href={`/pico/demos/play/${slug}`}
            >
              <img
                src={`/img/pico-demos/${image}.webp`}
                width="800"
                height="400"
                alt=""
              />
              <div className={styles.caption}>
                <h2>{title}</h2>
                <p>{description}</p>
              </div>
            </a>
          ))}
        </div>
      </main>
    </Layout>
  );
}
