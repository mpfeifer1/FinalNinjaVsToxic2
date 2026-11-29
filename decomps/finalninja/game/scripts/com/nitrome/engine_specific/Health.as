package com.nitrome.engine_specific
{
   import com.nitrome.engine.Encounter;
   import com.nitrome.engine.Rect;
   import flash.display.MovieClip;
   import flash.display.Sprite;
   
   public class Health extends Encounter
   {
      
      public var collision_rect:Rect;
      
      public function Health(param1:Sprite, param2:Game)
      {
         super(param1,param2,false);
         this.collision_rect = new Rect(param1.x + 11,param1.y + 34,38,30);
      }
      
      override public function intersects(param1:Rect) : Boolean
      {
         return this.collision_rect.intersects(param1);
      }
      
      override public function resolvePlayerCollision(param1:Player) : void
      {
         if(param1.health.value < 3)
         {
            ++param1.health.value;
            NitromeGame.timeline.health_panel.gotoAndStop("_" + g.player.health.value);
         }
         this.kill();
      }
      
      override public function resolveWeaponCollision(param1:Star) : void
      {
         if(g.player.health.value < 3)
         {
            ++g.player.health.value;
            NitromeGame.timeline.health_panel.gotoAndStop("_" + g.player.health.value);
         }
         this.kill();
      }
      
      public function kill() : void
      {
         if(!active)
         {
            return;
         }
         var _loc1_:MovieClip = new HealthFadeMC();
         NitromeGame.sound_manager.playSound("oishii");
         _loc1_.x = mc.x;
         _loc1_.y = mc.y;
         g.star_holder.addChild(_loc1_);
         g.scroller.map_array_layers[layer][map_y][map_x] = 0;
         active = false;
      }
      
      override public function contains(param1:Number, param2:Number) : Boolean
      {
         return this.collision_rect.contains(param1,param2);
      }
   }
}

