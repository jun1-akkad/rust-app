use laravel::testing::prelude::*;

#[laravel::test]
async fn the_param_route_shows_the_given_parameter(app: Application) {
    app.get("/param/hoge").await.assert_ok().assert_see("parameter: hoge!");
}
