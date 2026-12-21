import _Query__PetFavoritePhrase from "./__isograph/Query/PetFavoritePhrase/entrypoint.ts";

export const HomeRoute = function HomeRouteComponent({ data }) {
    const { fragmentReference, loadFragmentReference } = useImperativeReference(_Query__PetFavoritePhrase);
    return "Render";
};
