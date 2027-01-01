use app::http::handlers::tasks;
use app::models::Task;
use laravel::testing::prelude::*;

#[laravel::test]
async fn tasks_index_renders_existing_tasks(app: Application) -> laravel::Result<()> {
    let title = "Write Laravel Rust post";
    let task = Task::factory()
        .state(move |t, _| t.title(title.to_string()))
        .create()
        .await?;

    app.get(route!(tasks::index)?)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Tasks/Index")
        .has("tasks")
        .equals("tasks.0.id", task.id)
        .equals("tasks.0.title", title)
        .equals("tasks.0.completed", false);

    Ok(())
}

#[laravel::test]
async fn users_can_create_a_task(app: Application) -> laravel::Result<()> {
    let title = "Try Laravel Rust";

    app.post(route!(tasks::store)?)
        .form([("title", title)])
        .await
        .assert_redirect_to(route!(tasks::index)?);

    app.assert_database_has(
        "tasks",
        json!({
            "title": title,
            "completed": false,
        }),
    )
    .await;

    Ok(())
}

#[laravel::test]
async fn creating_a_task_requires_a_title(app: Application) -> laravel::Result<()> {
    app.post(route!(tasks::store)?)
        .form([("title", "")])
        .await
        .assert_invalid(&["title"]);

    app.assert_database_count("tasks", 0).await;

    Ok(())
}

#[laravel::test]
async fn users_can_toggle_and_delete_a_task(app: Application) -> laravel::Result<()> {
    let task = Task::factory().create().await?;

    app.patch(route!(tasks::update, &task)?)
        .await
        .assert_redirect_to(route!(tasks::index)?);

    let updated = Task::find_or_fail(task.id).await?;
    assert!(updated.completed);

    app.delete(route!(tasks::destroy, &task)?)
        .await
        .assert_redirect_to(route!(tasks::index)?);

    app.assert_model_missing(&task).await;

    Ok(())
}
