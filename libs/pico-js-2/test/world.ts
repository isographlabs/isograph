import { at } from './at';
import type { AnyNode, GraphApi } from './reference';

/** A nested object: the record that a link holds, read with a selection. */
export type SelectedLink = {
  readonly link: number;
  readonly selection: number;
  /** `Fresh` creates a new node each time the join selects. */
  readonly storage: 'Stored' | 'Fresh';
};

/** What a derived node computes for one record. */
export type Selection =
  | {
      readonly kind: 'Object';
      readonly scalars: ReadonlyArray<number>;
      readonly links: ReadonlyArray<SelectedLink>;
      /** `Previous` returns the previous array when its items are the same. */
      readonly equalResult: 'Previous' | 'New';
    }
  | { readonly kind: 'Parity'; readonly scalars: ReadonlyArray<number> }
  /** A computation that reads both selections and returns one of them. */
  | ({ readonly kind: 'Condition' } & Alternatives)
  /** A join that selects one of the selections. */
  | ({ readonly kind: 'ConditionJoin' } & Alternatives)
  /** Follows a link until it holds no record, and ends at `otherwise`. */
  | {
      readonly kind: 'Root';
      readonly link: number;
      readonly otherwise: number;
    }
  /** The scalar of the record that a link holds. */
  | {
      readonly kind: 'LinkedScalar';
      readonly link: number;
      readonly scalar: number;
    }
  /** A join of the source of the record that holds a node. */
  | { readonly kind: 'Pointer' }
  /** `Pointer` of the record that a link holds. A join is the link. */
  | { readonly kind: 'LinkedPointer'; readonly link: number };

type Alternatives = {
  readonly scalar: number;
  readonly even: number;
  readonly odd: number;
};

export type Graph = {
  readonly recordCount: number;
  readonly scalarCount: number;
  readonly linkCount: number;
  readonly selections: ReadonlyArray<Selection>;
};

export type PointerTarget =
  | {
      readonly kind: 'Scalar';
      readonly record: number;
      readonly scalar: number;
    }
  | {
      readonly kind: 'Node';
      readonly record: number;
      readonly selection: number;
    };

/** A node, and what the test knows about it. */
export type Track = {
  readonly key: string;
  readonly kind: 'Source' | 'Computation' | 'Join';
  readonly node: AnyNode;
  readonly reads: ReadonlyArray<Track>;
  /**
   * The value of a source or the latest result of a computation. A value that
   * is a node is stored as the `Track` of that node.
   */
  value: unknown;
  /** Counts the changes of the value. */
  changes: number;
};

export type Observer = {
  readonly created: (track: Track) => void;
  readonly runs: (
    track: Track,
    values: ReadonlyArray<unknown>,
    previous: unknown,
  ) => void;
  readonly returned: (track: Track, value: unknown) => void;
};

export function isTrack(value: unknown): value is Track {
  return typeof value === 'object' && value != null && 'changes' in value;
}

export function nodeOf(value: unknown): unknown {
  return isTrack(value) ? value.node : value;
}

/** The nodes of one graph, built with one implementation of the API. */
export class World {
  readonly tracks: Array<Track> = [];
  readonly #api: GraphApi;
  readonly #graph: Graph;
  readonly #observer: Observer | undefined;
  readonly #byKey = new Map<string, Track>();

  constructor(api: GraphApi, graph: Graph, observer?: Observer) {
    this.#api = api;
    this.#graph = graph;
    this.#observer = observer;
    for (let record = 0; record < graph.recordCount; record += 1) {
      for (let scalar = 0; scalar < graph.scalarCount; scalar += 1) {
        this.#createSource(`scalar ${record}.${scalar}`, 0);
      }
      for (let link = 0; link < graph.linkCount; link += 1) {
        this.#createSource(`link ${record}.${link}`, null);
      }
      this.#createSource(`pointer ${record}`, this.#nothing());
    }
  }

  scalar(record: number, scalar: number): Track {
    return this.#existing(`scalar ${record}.${scalar}`);
  }

  link(record: number, link: number): Track {
    return this.#existing(`link ${record}.${link}`);
  }

  pointer(record: number): Track {
    return this.#existing(`pointer ${record}`);
  }

  target(target: PointerTarget): Track {
    switch (target.kind) {
      case 'Scalar':
        return this.scalar(target.record, target.scalar);
      case 'Node':
        return this.node(target.record, target.selection);
    }
  }

  /** The node with the same key as a node of another world. */
  counterpart(track: Track): Track {
    const found = this.#byKey.get(track.key);
    if (found !== undefined) {
      return found;
    }
    const match = /^node (\d+)\.(\d+)/.exec(track.key);
    if (match == null) {
      return this.#nothing();
    }
    this.node(Number(match[1]), Number(match[2]));
    return this.#existing(track.key);
  }

  node(
    record: number,
    selection: number,
    storage: SelectedLink['storage'] = 'Stored',
  ): Track {
    const key = `node ${record}.${selection}`;
    const stored = this.#byKey.get(key);
    // Without an observer the world is the reference, which has one node for
    // each key, so that a cycle returns to a node that is already running.
    if (
      stored !== undefined &&
      (storage === 'Stored' || this.#observer === undefined)
    ) {
      return stored;
    }
    return this.#createNode(key, record, selection);
  }

  write(source: Track, value: unknown): void {
    source.value = value;
    source.changes += 1;
    this.#api.writeSource(source.node, nodeOf(value));
  }

  read(track: Track): unknown {
    return track.kind === 'Source'
      ? track.value
      : this.#api.readDerivedNode(track.node);
  }

  #createNode(key: string, record: number, index: number): Track {
    const selection = at(this.#graph.selections, index);
    switch (selection.kind) {
      case 'Object': {
        const scalars = selection.scalars.map((scalar) =>
          this.scalar(record, scalar),
        );
        const links = selection.links.map((selected, position) =>
          this.#createSelectingJoin(
            `${key} link ${position}`,
            this.link(record, selected.link),
            (target) =>
              target == null
                ? this.#nothing()
                : this.node(
                    target as number,
                    selected.selection,
                    selected.storage,
                  ),
          ),
        );
        return this.#createComputation(
          key,
          [...scalars, ...links],
          (values, previous) => {
            const value = [record, ...values];
            return selection.equalResult === 'Previous' &&
              Array.isArray(previous) &&
              value.every((item, position) => item === previous[position])
              ? previous
              : value;
          },
        );
      }
      case 'Parity':
        return this.#createComputation(
          key,
          selection.scalars.map((scalar) => this.scalar(record, scalar)),
          (values) =>
            values.reduce<number>((sum, item) => sum + (item as number), 0) % 2,
        );
      case 'Condition':
        return this.#createComputation(
          key,
          [
            this.scalar(record, selection.scalar),
            this.node(record, selection.even),
            this.node(record, selection.odd),
          ],
          ([scalar, even, odd]) => ((scalar as number) % 2 === 0 ? even : odd),
        );
      case 'ConditionJoin':
        return this.#createSelectingJoin(
          key,
          this.scalar(record, selection.scalar),
          (scalar) =>
            this.node(
              record,
              (scalar as number) % 2 === 0 ? selection.even : selection.odd,
            ),
        );
      case 'Root':
        return this.#createSelectingJoin(
          key,
          this.link(record, selection.link),
          (target) =>
            target == null
              ? this.node(record, selection.otherwise)
              : this.node(target as number, index),
        );
      case 'LinkedScalar':
        return this.#createSelectingJoin(
          key,
          this.link(record, selection.link),
          (target) =>
            target == null
              ? this.#nothing()
              : this.scalar(target as number, selection.scalar),
        );
      case 'Pointer':
        return this.#createJoin(key, this.pointer(record));
      case 'LinkedPointer':
        return this.#createJoin(
          key,
          this.#createSelectingJoin(
            `${key} pointer`,
            this.link(record, selection.link),
            (target) => this.pointer((target as number | null) ?? record),
          ),
        );
    }
  }

  /** The node whose value is `null`, for a link that holds no record. */
  #nothing(): Track {
    return (
      this.#byKey.get('nothing') ??
      this.#createComputation('nothing', [], () => null)
    );
  }

  #createSource(key: string, value: unknown): void {
    this.#add({
      key,
      kind: 'Source',
      node: this.#api.createSourceNode(nodeOf(value)),
      reads: [],
      value,
      changes: 0,
    });
  }

  #createComputation(
    key: string,
    reads: ReadonlyArray<Track>,
    compute: (values: ReadonlyArray<unknown>, previous: unknown) => unknown,
  ): Track {
    const track: Track = this.#add({
      key,
      kind: 'Computation',
      node: this.#api.createDerivedNode(
        reads.map((read) => read.node),
        (values, previous) => {
          this.#observer?.runs(track, values, previous);
          const value = compute(values, previous);
          this.#observer?.returned(track, value);
          return nodeOf(value);
        },
      ),
      reads,
      value: undefined,
      changes: 0,
    });
    return track;
  }

  #createSelectingJoin(
    key: string,
    outer: Track,
    select: (value: unknown) => Track,
  ): Track {
    return this.#createJoin(
      key,
      this.#createComputation(`${key} selector`, [outer], ([value]) =>
        select(value),
      ),
    );
  }

  #createJoin(key: string, link: Track): Track {
    return this.#add({
      key,
      kind: 'Join',
      node: this.#api.createJoinNode(link.node),
      reads: [link],
      value: undefined,
      changes: 0,
    });
  }

  #add(track: Track): Track {
    this.tracks.push(track);
    if (!this.#byKey.has(track.key)) {
      this.#byKey.set(track.key, track);
    }
    this.#observer?.created(track);
    return track;
  }

  #existing(key: string): Track {
    const track = this.#byKey.get(key);
    if (track === undefined) {
      throw new Error(`no node has the key ${key}`);
    }
    return track;
  }
}
