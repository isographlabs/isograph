import _Query__PetFavoritePhrase from "./__isograph/Query/PetFavoritePhrase/entrypoint.ts";

import { iso } from "@iso";
export const HomeRoute = function HomeRouteComponent({ data }) {
    const { fragmentReference, loadFragmentReference } = useImperativeReference(_Query__PetFavoritePhrase);
    return labels.map(iso => iso("Render"));
};
