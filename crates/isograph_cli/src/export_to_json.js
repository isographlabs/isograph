const path = process.argv[process.argv.length - 1];
import('node:url')
  .then(({ pathToFileURL }) => import(pathToFileURL(path).href))
  .then((m) => {
    const config = m.default ?? m;
    // A timer or an open handle in the config would keep the process running.
    process.stdout.write(JSON.stringify(config), () => process.exit(0));
  })
  .catch((err) => {
    console.error(err);
    process.exit(1);
  });
