export const trafficDemo = {
  title: 'Traffic control',
  slug: 'traffic/',
  image: 'traffic',
  imageAlt: 'A street map of Königsberg with traffic on the seven bridges.',
  description:
    'Close a bridge in Königsberg and watch drivers find another way across the river. Switch libraries to compare frame rates.',
};

export const demos = [
  trafficDemo,
  {
    title: 'Hot Potato Relay',
    slug: 'successors/',
    image: 'successors',
    imageAlt: 'Two runners pass a steaming potato in the Hot Potato Relay.',
    description:
      'Everyone passes the potato to one person. Change who passes to whom and see how quickly each library finds who holds it after a given number of passes.',
  },
  {
    title: 'The repository weigh-in',
    slug: 'directory-sizes/',
    image: 'directory-sizes',
    imageAlt: 'Pigeons weigh a stack of folders on a scale.',
    description:
      'Put a Git repository on the scale. Replay real commits and see how quickly each library updates folder sizes as files grow, shrink, or move.',
  },
  {
    title: 'Premier League standings',
    slug: 'standings/',
    image: 'standings',
    imageAlt: 'A Premier League table between illustrations of footballers.',
    description:
      'Feed a season’s scores into the results teleprinter, one match at a time. Each library updates the clubs’ records and ranks the league again.',
  },
  {
    title: 'Pico Explorer',
    slug: '',
    image: 'explorer',
    imageAlt:
      'Pico Explorer shows a price source and three derived computations.',
    description:
      'Edit a source, batch writes, or retain a computation. Follow the changes through a live Pico dependency graph.',
  },
];
