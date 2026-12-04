import Head from '@docusaurus/Head';
import useBaseUrl from '@docusaurus/useBaseUrl';
import Layout from '@theme/Layout';
import styles from '../../css/pico-demos.module.css';
import { demos } from '../../data/picoDemos';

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
