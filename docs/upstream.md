# Authenticated feed compatibility

At 62ec20c2b9f with topic_voting_enabled, GET api/topic-summaries as an authenticated restricted user produced HTTP 500. PostgreSQL rejected a multi-column IN subquery. The Topic Voting votes_filter adds topics.* and current_user_voted to the SELECT list. DiscussionResource appends topics.id.

Upstream task: change the inner latest.select(:id) projection to latest.reselect(:id) in app/resources/discussion_resource.rb. Add request specs for authenticated list, discussion and post reads with Topic Voting enabled and a private category. Require 200 for an allowed viewer and no leaked rows for the outsider. Check muted and unlisted topics too. Keep this change in the headless repository. The disposable fixture currently disables the setting.
