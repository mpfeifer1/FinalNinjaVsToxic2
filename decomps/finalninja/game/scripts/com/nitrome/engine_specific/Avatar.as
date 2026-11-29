package com.nitrome.engine_specific
{
   import com.nitrome.accounts.NitromeAvatarInGame;
   import com.nitrome.accounts.NitromeAvatarManager;
   import com.nitrome.accounts.Ticker;
   import com.nitrome.engine.Encounter;
   import com.nitrome.engine.Rect;
   import flash.display.Sprite;
   
   public class Avatar extends Encounter
   {
      
      public var collision_rect:Rect;
      
      public var index:int;
      
      protected var detectFrame:int;
      
      public function Avatar(param1:Sprite, param2:int, param3:Game)
      {
         var _loc4_:Number = param1.x;
         var _loc5_:Number = param1.y;
         this.index = param2;
         if(Boolean(NitromeAvatarManager.avatars) && Boolean(NitromeAvatarManager.avatars[param2]))
         {
            param1 = NitromeAvatarManager.avatars[param2].mc;
         }
         else
         {
            param1 = new NitromeAvatarInGame();
            (param1 as NitromeAvatarInGame).avatarSetUp(false,NitromeAvatarInGame.SIZE_32,param2);
         }
         param1.x = _loc4_ + 20;
         param1.y = _loc5_ + 39;
         super(param1,param3,false);
         this.collision_rect = new Rect(param1.x,param1.y,27,31);
         this.detectFrame = -200;
      }
      
      private function collect() : *
      {
         if(g.frame_count - this.detectFrame >= 200)
         {
            Ticker.instance.tryToCollectAvatar(this.index);
            this.detectFrame = g.frame_count;
         }
      }
      
      override public function resolvePlayerCollision(param1:Player) : void
      {
         this.collect();
      }
      
      override public function resolveWeaponCollision(param1:Star) : void
      {
         this.collect();
      }
      
      override public function intersects(param1:Rect) : Boolean
      {
         if(!mc.visible || !(mc as NitromeAvatarInGame).display.visible)
         {
            return false;
         }
         return this.collision_rect.intersects(param1);
      }
   }
}

