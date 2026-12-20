# Run only through the isolated Cortex fixture.
abort unless Rails.env.development? && ActiveRecord::Base.connection.current_database == "cortex_disposable" && GlobalSetting.redis_db.to_i==12
path="/tmp/cortex-fixture.json"
data=JSON.parse(File.read(path))
group=Group.find_by!(name:"cortexreaders")
writer=User.find(data["writer"]["id"])
category=Category.new(name:"Atlas #{SecureRandom.hex(3)}",user:Discourse.system_user)
category.set_permissions(group=>:full)
category.save!
memories=[
["Zephyr","Our API serves requests from the production pool."],
["Production pool","Traffic follows the primary region in the routing table."],
["Primary region","Our primary cluster runs in Dublin."],
["Recovery site","A warm standby takes nightly snapshots."],
["Edge routing","The gateway terminates TLS."],
["DNS records","The edge record has a 60 second TTL."],
["Load balancer","Health probes check the status endpoint."],
["Certificates","Renewal jobs start a month before expiry."],
["Ingress","Internal requests go through the gateway."],
["Cache policy","Clients revalidate after five minutes."],
["Object storage","Static assets live in a separate bucket."],
["Backups","Encrypted backups expire after 30 days."],
["Read replicas","Reporting queries use a replica."],
["Event stream","Consumers commit offsets after handling messages."],
["Service health","The status dashboard uses synthetic probes."],
["Pager rotation","Two engineers cover each shift."],
["Log archive","The archive rotates every week."],
["Metrics","Track request duration at the edge."],
["Tracing","Correlate logs by trace ID."],
["Error budget","The availability target sits at 99.95 percent."],
["Release train","Ship on Tuesday mornings."],
["Build agents","Workers rebuild from clean images."],
["Package registry","Tag releases by commit ID."],
["Canary","Send one percent of traffic to the canary."],
["Rollback","Promote the previous image to revert."],
["Stage","Smoke tests execute before promotion."],
["Access review","Review memberships at each quarter end."],
["Key rotation","Rotate application keys after 90 days."],
["Audit log","Store append-only audit records."],
["Deploy keys","Scope permissions to a single project."],
["Onboarding","New teammates pair on their first release."],
["Maintenance","Announce upgrades a week ahead."]
]
def publish(user,attrs)
  PostCreator.create!(user,attrs.merge(skip_validations:true,skip_jobs:true))
end
topics=memories.map do |title,text|
  publish(writer,title:title,category:category.id,raw:"#{text}\n\nSource: Operations handbook\n\nCortex v1 remember op=#{SecureRandom.uuid}").topic_id
end
links=[[0,1],[1,2],[1,3],[4,0],[5,4],[6,4],[7,8],[8,6],[9,4],[10,9],[11,10],[12,11],[13,12],[13,18],[14,1],[15,14],[16,18],[17,14],[18,17],[19,17],[19,15],[20,0],[21,20],[22,21],[23,20],[24,23],[25,23],[25,21],[26,27],[27,29],[28,26],[29,22],[30,26],[30,15],[31,24],[31,19],[31,11],[5,7],[7,9],[6,9],[8,0],[10,3],[11,3],[12,3],[14,16],[15,16],[17,13],[20,24],[22,25],[26,29],[27,28],[30,28],[31,30]]
links.each do |i,j|
  publish(writer,topic_id:topics[i],reply_to_post_number:1,raw:"Cortex v1 associate target=#{topics[j]} relation=depends_on op=#{SecureRandom.uuid}")
end
publish(User.find(data["visitor"]["id"]),topic_id:topics[2],raw:"Did the migration finish? I still see Dublin in the handbook.")
data["film"]=category.id
data["film_topics"]=topics
File.write(path,data.to_json)
