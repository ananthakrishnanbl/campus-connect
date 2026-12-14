/*
 * PLACEHOLDER: Nearby (design screen 04)
 *
 * How to implement:
 * 1. Commands needed (not written yet), for example:
 *      update_location(lat: f64, lng: f64)
 *      nearby_users() -> Vec<{ username, name, profile_pic, distance_m }>
 *      set_visibility(visible: bool)
 * 2. Get the position with @tauri-apps/plugin-geolocation and ask for the
 *    Android location permission.
 * 3. Publish it on an interval while the app is active and visible.
 * 4. Draw the radar rings (250 m, 500 m, 1 km) and list people closest first.
 *    The server should filter to 1 km and return rounded distances only.
 */
export default function Nearby() {
  return (
    <main className="page">
      <h1 className="title">Nearby</h1>
      <p className="soon">People around you will show up here.</p>
    </main>
  );
}
