/*
 * PLACEHOLDER: Profile (design screens 08 and 15)
 *
 * How to implement:
 * 1. Commands needed (not written yet), for example:
 *      get_profile() -> { username, name, bio, gender, profile_pic, friend_count }
 *      update_profile(..), upload_profile_pic(path), logout()
 * 2. logout() should delete the token in secure storage and close the socket.
 *    Then call endSession() from useAuth(); the route guard shows Welcome.
 */
export default function Profile() {
  return (
    <main className="page">
      <h1 className="title">Profile</h1>
      <p className="soon">Your profile will show up here.</p>
    </main>
  );
}
