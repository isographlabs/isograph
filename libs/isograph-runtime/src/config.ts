/** What the runtime reads about the project, besides the artifacts. The project's runtime
 * module closes over one config and re-exports each function that takes it. */
export type RuntimeConfig = {
  /** The response key under which every composite response object holds its concrete
   * entity's name. */
  readonly discriminatorResponseKey: string;
};
