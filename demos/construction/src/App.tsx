// HomePage.tsx and its load plan are written in the { value, map } design, which the runtime does not implement yet,
// so the app constructs nothing and shows this note.
export function App() {
  return (
    <p>
      HomePage is a sketch of the {'{ value, map }'} design. The runtime does
      not run its load plan yet.
    </p>
  );
}
