# Only for the disposable Discourse integration instance.
abort unless Rails.env.development? && ActiveRecord::Base.connection.current_database == "cortex_disposable" && GlobalSetting.redis_db.to_i == 12
SiteSetting.topic_voting_enabled = false
SiteSetting.max_topics_per_day = 200
path = "/tmp/cortex-fixture.json"
group = Group.find_or_create_by!(name: "cortexreaders")
system = Discourse.system_user
case ENV.fetch("FIXTURE")
when "native-edit", "native-move", "native-delete"
  data = JSON.parse(File.read(path))
  topic = Topic.find_by!(category_id: data.fetch("native"), id: data.fetch("native_ids").last)
  if ENV["FIXTURE"] != "native-delete"
    city = ENV["FIXTURE"] == "native-edit" ? "Oslo" : "Bergen"
    post = topic.first_post
    post.revise(post.user, {raw: "The cluster moved to #{city}."}, {skip_validations: true})
  else
    topic.trash!(system)
  end
when "cross"
  data = JSON.parse(File.read(path))
  private_group = Group.find_or_create_by!(name: "cortexlinkwriters")
  writer = User.find(data.fetch("writer").fetch("id"))
  private_group.add(writer) unless private_group.users.exists?(writer.id)
  {"cross_source" => group, "cross_target" => private_group}.each do |key, audience|
    category = Category.new(name: "Cross #{SecureRandom.hex(5)}", user: system)
    category.set_permissions(audience => :full)
    category.save!
    data[key] = category.id
  end
  File.write(path, data.to_json)
when "discovery"
  data = JSON.parse(File.read(path))
  category = Category.new(name: "Discovery #{SecureRandom.hex(4)}", user: system)
  category.set_permissions(group => :full)
  category.save!
  writer = User.find(data["writer"]["id"])
  create = lambda do |title, raw|
    PostCreator.create!(writer, title: title, raw: raw, category: category.id, skip_validations: true, skip_jobs: true).topic_id
  end
  region = create.call("Where is the cluster?", "The cluster lives in Helsinki.")
  deploy = create.call("Deployment checklist", "See our [cluster location](/t/-/#{region}).")
  launch = create.call("Zephyr rollout plan", "Review the [deployment checklist](/t/-/#{deploy}).")
  data["native"] = category.id
  data["native_ids"] = [launch, deploy, region]
  File.write(path, data.to_json)
when "drop-feedback"
  data = JSON.parse(File.read(path))
  topic = Topic.find_by!(category_id: data.fetch("links"), title: "Graph source #{data.fetch("links")}")
  vote = topic.posts.where(user_id: data["editor"]["id"]).order(post_number: :desc).first!
  abort unless vote.raw.start_with?("Cortex v1 reinforce ")
  vote.trash!(system)
when "links", "review", "society", "hide-link", "show-link"
  data = JSON.parse(File.read(path))
  if %w[links review society].include?(ENV["FIXTURE"])
    category = Category.new(name: "Graph test #{SecureRandom.hex(4)}", user: system)
    category.set_permissions(group => :full)
    category.save!
    data[ENV["FIXTURE"]] = category.id
    File.write(path,data.to_json)
  else
    topic = Topic.find_by!(category_id: data["links"], title: "Graph middle #{data["links"]}")
    topic.first_post.update_columns(hidden: ENV["FIXTURE"] == "hide-link")
  end
when "demo"
  data = JSON.parse(File.read(path))
  category = Category.new(name: "Parcel demo #{SecureRandom.hex(4)}", user: system)
  category.set_permissions(group => :full)
  category.save!
  post = PostCreator.create!(system, title: "Cortex permission sentinel", raw: "A synthetic visibility check for this new forum category.", category: category.id, skip_validations: true)
  data["demo"] = category.id
  data["demo_sentinel"] = post.topic_id
  File.write(path, data.to_json)
when "revoke", "restore", "remove"
  data = JSON.parse(File.read(path))
  writer = User.find(data["writer"]["id"])
  if ENV["FIXTURE"] == "remove"
    topics = Topic.where(category_id: data["corpus"], user_id: writer.id).order(id: :desc)
    topics.where("title LIKE ?", "Delete fixture %").first!.trash!(system)
    archive = Category.find_or_initialize_by(name: "Cortex archive")
    archive.user = system
    archive.set_permissions(group => :full)
    archive.save!
    topics.where("title LIKE ?", "Move fixture %").first!.change_category_to_id(archive.id)
  elsif ENV["FIXTURE"] == "revoke"
    group.remove(writer)
  elsif !group.users.exists?(writer.id)
    group.add(writer)
  end
when "edit"
  data = JSON.parse(File.read(path))
  post = Topic.find(data["long"]).first_post
  user = post.user
  raw = post.raw.sub(/Another paragraph.\n\n(?!Source: )/, "Another paragraph.\n\nSource: page test\n\n")
  post.revise(user, {raw: raw}, {skip_validations: true}) if raw != post.raw
  recent = Topic.where(category_id: data["corpus"]).where("title LIKE ?", "In place edit %").order(id: :desc).first!.first_post
  recent.revise(recent.user, {raw: recent.raw.sub("Before", "After")}, {skip_validations: true})
when "pages"
  data = JSON.parse(File.read(path))
  user = User.find(data["editor"]["id"])
  posts = (1..51).map do |n|
    PostCreator.create!(user, title: "Pagination reference number #{n}", raw: "Page #{n} contains test data.\n\nAnother paragraph.\n\nSource: page test\n\nCortex v1 remember op=#{SecureRandom.uuid}", category: data["pages"], skip_validations: true, skip_jobs: true)
  end
  (2..23).each do |n|
    raw = n == 23 ? "Cortex v1 correct base=1\n\nLast visible replacement." : "Ordinary pagination reply number #{n}."
    p = PostCreator.create!(user, topic_id: posts.first.topic_id, raw: raw, skip_validations: true, skip_jobs: true)
    p.update_columns(hidden: true) if n == 10
  end
  data["long"] = posts.first.topic_id
  data["ids"] = posts.map(&:topic_id)
  File.write(path, data.to_json)
when "setup"
  SiteSetting.disable_emails = "yes"
  SiteSetting.rate_limit_create_topic = 0
  SiteSetting.rate_limit_create_post = 0
  SiteSetting.unique_posts_mins = 0
  SiteSetting.approve_post_count = 1
  result = {}
  %w[writer editor outsider queued visitor].each do |role|
    name = "cx#{role}"
    pw = SecureRandom.hex(20)
    user = User.find_or_initialize_by(username: name)
    user.update!(email: "#{name}@example.org", active: true, approved: true, password: pw, trust_level: role == "queued" ? 0 : 2)
    user.activate unless user.email_confirmed?
    group.add(user) unless role == "outsider" || group.users.exists?(user.id)
    key = ApiKey.create!(user: user, created_by: system, description: "Cortex test")
    result[role] = {id: user.id, username: name, key: key.key, password: pw}
  end
  %w[corpus pages].each do |name|
    category = Category.find_or_initialize_by(name: "Cortex #{name}")
    category.user = system
    category.set_permissions(group => :full)
    category.save!
    result[name] = category.id
  end
  post = PostCreator.create!(system, title: "Cortex permission sentinel", raw: "This topic verifies the private test category.", category: result["corpus"], skip_validations: true)
  result["sentinel"] = post.topic_id
  File.open(path,"w",0600){|f| f.write(result.to_json)}
else
  abort "unknown fixture"
end
