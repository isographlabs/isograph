export const user = iso(`field Root.user to User`)(() => null);
const   notIso  =  'stays as it is';
export const page = iso(`field Root.page=>{user{id}}`)(({ data }) => data);
