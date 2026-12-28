import CodeBlock from './CodeBlock';

export default function () {
  return (
    <div className="padding-bottom--xl padding-top--xl alt-background">
      <div className="container">
        <div className="row">
          <div className="col">
            <div className="kicker">I'm ready to learn more</div>
            <h2 className="text--center margin-bottom--lg">
              Defining Isograph components
            </h2>
          </div>
        </div>

        <div className="row">
          <div className="col col--5">
            <p>
              Isograph components are defined using an <code>iso</code> literal,
              in which we tell the Isograph compiler the name of the component (
              <code>PetCard</code>) and the type on which that component can be
              accessed (the type <code>Pet</code>).
            </p>
            <p>
              We also specify the data that that component requires (e.g.{' '}
              <code>name</code>). Dependencies on other components, such as{' '}
              <code>Avatar</code>, are declared in the same way!
            </p>
            <p>
              To this <code>iso</code> literal, we pass a function that returns
              the actual component that will be rendered. This is just a plain
              ol' React component, and all of the React features you would
              expect (e.g. state, context and suspense) work here.
            </p>
            <h3>Subcomponents</h3>
            <p>
              A typical Isograph app will be composed of many layers of Isograph
              components, before it bottoms out at fields that request data from
              a server.
            </p>
            <p>
              In this example, <code>Avatar</code> is another Isograph
              component. In <code>PetCard</code>, we render it directly, and we
              don't pass anything down to it &mdash; even though the{' '}
              <code>Avatar</code> component itself requires data (
              <code>name</code> and <code>photoUrl</code>)!
            </p>
          </div>
          <div className="col col--7">
            <CodeBlock className="bordered-codeblock" language="tsx">
              {resolverDefinition.trim()}
            </CodeBlock>
          </div>
        </div>
      </div>
    </div>
  );
}

const resolverDefinition = `
import { useCell } from '@isograph/react';
import { iso } from '../__isograph/iso';

export const PetCard = iso(\`
  field Pet.PetCard {
    Avatar
    name
  }
\`)(({ data }) => {
  return function PetCardComponent({
    onSelect,
  }: {
    readonly onSelect: () => void;
  }) {
    const { Avatar, name } = useCell(data);
    return (
      <button type="button" onClick={onSelect}>
        <Avatar />
        {name}
      </button>
    );
  };
});

export const Avatar = iso(\`
  field Pet.Avatar {
    name
    photoUrl
  }
\`)(({ data }) => {
  return function AvatarComponent() {
    const { name, photoUrl } = useCell(data);
    return <img src={photoUrl} alt={name} width={48} />;
  };
});
`;
